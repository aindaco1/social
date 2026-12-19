#if SIRI_PREVIEW && os(macOS) && arch(arm64) && compiler(>=6.4) && canImport(AppIntents, _version: 301.2.12.2)
import AppIntents

@available(macOS 27.3, *)
@AppIntent(.tool)
struct ScheduledPostCountIntent: AppIntent {
    static let title: LocalizedStringResource = "Count Scheduled Posts"
    static let description = IntentDescription("Count scheduled posts in the current local Social dashboard without reading their text.")
    static var authenticationPolicy: IntentAuthenticationPolicy { .requiresLocalDeviceAuthentication }

    func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        try Task.checkCancellation()
        let count = dw_siri_scheduled_posts()
        let message = switch count {
        case ..<0: "The scheduled post count is unavailable."
        case 0: "No posts are scheduled."
        case 1: "One post is scheduled."
        default: "\(count) posts are scheduled."
        }
        return .result(value: message, dialog: "\(message)")
    }
}

@available(macOS 27.3, *)
private func scheduleReview(_ weekend: Bool) throws -> String {
    try Task.checkCancellation()
    let result = dw_siri_post_review(weekend ? 1 : 0)
    guard result.total >= 0 else { return "Open the Social calendar to check the schedule. Validation was unavailable." }
    let period = weekend ? "this weekend" : "today"
    if result.total == 0 { return "No posts are scheduled \(period)." }
    let unit = result.total == 1 ? "post" : "posts"
    return "\(result.total) \(unit) scheduled \(period). \(result.problems) with validation errors."
}

@available(macOS 27.3, *)
@AppIntent(.tool)
struct WeekendPostReviewIntent: AppIntent {
    static let title: LocalizedStringResource = "Check Weekend Posts"
    static let description = IntentDescription("Count scheduled posts with local validation problems on Saturday and Sunday in the Social calendar time zone.")
    static var supportedModes: IntentModes { .background }
    static var authenticationPolicy: IntentAuthenticationPolicy { .requiresLocalDeviceAuthentication }
    @concurrent func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        let message = try scheduleReview(true)
        return .result(value: message, dialog: "\(message)")
    }
}

@available(macOS 27.3, *)
@AppIntent(.tool)
struct TodayPostReviewIntent: AppIntent {
    static let title: LocalizedStringResource = "Check Today’s Posts"
    static let description = IntentDescription("Check scheduled posts for today using Social’s local publishing rules, without publishing.")
    static var supportedModes: IntentModes { .background }
    static var authenticationPolicy: IntentAuthenticationPolicy { .requiresLocalDeviceAuthentication }
    @concurrent func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        let message = try scheduleReview(false)
        return .result(value: message, dialog: "\(message)")
    }
}
#endif
