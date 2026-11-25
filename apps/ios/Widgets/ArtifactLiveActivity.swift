import CodyncKit
import SwiftUI
import WidgetKit

/// A running export or render (`ArtifactActivityAttributes`): its title, its phase and, when the app can say, how far
/// along it is. The app starts and ends it locally; tapping opens the artifact or its chat.
struct ArtifactLiveActivity: Widget {
    var body: some WidgetConfiguration {
        ActivityConfiguration(for: ArtifactActivityAttributes.self) { context in
            ArtifactActivityCard(attributes: context.attributes, state: context.state)
                .activityBackgroundTint(Palette.surface)
                .activitySystemActionForegroundColor(Palette.text)
                .widgetURL(context.attributes.link ?? AppEnvironment.current.link("computers"))
        } dynamicIsland: { context in
            DynamicIsland {
                DynamicIslandExpandedRegion(.leading) {
                    ArtifactActivityMark(kind: context.attributes.kind, size: 26)
                        .frame(maxHeight: .infinity)
                }
                DynamicIslandExpandedRegion(.center) {
                    VStack(spacing: 3) {
                        Text(L10n.tr(context.attributes.title))
                            .font(.system(size: 15, weight: .semibold))
                            .foregroundStyle(Palette.text)
                        Text(L10n.tr(context.state.phase))
                            .font(.system(size: 13))
                            .foregroundStyle(Palette.secondary)
                            .contentTransition(.interpolate)
                    }
                    .lineLimit(1)
                    .multilineTextAlignment(.center)
                    .frame(maxWidth: .infinity)
                }
                DynamicIslandExpandedRegion(.bottom) {
                    ArtifactActivityProgress(state: context.state, compact: false)
                        .padding(.horizontal, 4)
                }
            } compactLeading: {
                ArtifactActivityMark(kind: context.attributes.kind, size: 20)
            } compactTrailing: {
                if let progress = context.state.progress {
                    Text("\(Int((progress * 100).rounded()))%")
                        .font(.system(size: 12, weight: .semibold))
                        .monospacedDigit()
                        .foregroundStyle(Palette.text)
                } else {
                    Image(systemName: context.attributes.kind == .export ? "doc.badge.arrow.up" : "film")
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(Palette.text)
                }
            } minimal: {
                ArtifactActivityMark(kind: context.attributes.kind, size: 20)
                    .accessibilityLabel(L10n.tr(context.attributes.title))
            }
            .keylineTint(Palette.accent)
            .widgetURL(context.attributes.link ?? AppEnvironment.current.link("computers"))
        }
    }
}

private struct ArtifactActivityCard: View {
    let attributes: ArtifactActivityAttributes
    let state: ArtifactActivityAttributes.ContentState

    var body: some View {
        HStack(alignment: .top, spacing: 12) {
            ArtifactActivityMark(kind: attributes.kind, size: 32)
            VStack(alignment: .leading, spacing: 5) {
                Text(L10n.tr(attributes.title))
                    .font(.system(size: 15, weight: .semibold))
                    .foregroundStyle(Palette.text)
                    .lineLimit(1)
                Text(L10n.tr(state.phase))
                    .font(.system(size: 13))
                    .foregroundStyle(Palette.secondary)
                    .lineLimit(2)
                ArtifactActivityProgress(state: state, compact: true)
            }
            Spacer(minLength: 0)
        }
        .padding(4)
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

private struct ArtifactActivityProgress: View {
    let state: ArtifactActivityAttributes.ContentState
    let compact: Bool

    var body: some View {
        if state.finished {
            Label("Done", systemImage: "checkmark.circle.fill")
                .font(.system(size: 12, weight: .medium))
                .foregroundStyle(Palette.secondary)
        } else if let progress = state.progress {
            HStack(spacing: 8) {
                ProgressView(value: min(max(progress, 0), 1))
                    .progressViewStyle(.linear)
                    .tint(Palette.accent)
                if !compact {
                    Text("\(Int((progress * 100).rounded()))%")
                        .font(.system(size: 12, weight: .medium))
                        .monospacedDigit()
                        .foregroundStyle(Palette.secondary)
                }
            }
        } else {
            Label("Working", systemImage: "hourglass")
                .font(.system(size: 12, weight: .medium))
                .foregroundStyle(Palette.secondary)
        }
    }
}

private struct ArtifactActivityMark: View {
    let kind: ArtifactActivityAttributes.Kind
    let size: CGFloat

    var body: some View {
        ZStack {
            Circle()
                .fill(Palette.accentDim)
                .frame(width: size, height: size)
            Image(systemName: kind == .export ? "doc.badge.arrow.up" : "film")
                .font(.system(size: size * 0.45, weight: .semibold))
                .foregroundStyle(Palette.accent)
        }
        .accessibilityHidden(true)
    }
}
