import CodyncKit
import SwiftUI

/// The frame an artifact is shown in ("View in"). The card's thumbnail takes the same choice, kept for the app.
enum ArtifactDevice: String, CaseIterable, Identifiable {
    case none
    case iphone
    case pixel
    case desktop

    /// Where the choice is kept, shared by the card's thumbnail and the viewer.
    static let storageKey = "artifactDevice"

    var id: String { rawValue }

    var label: String {
        switch self {
        case .none: "Full size"
        case .iphone: "iPhone 15 Pro"
        case .pixel: "Pixel"
        case .desktop: "Desktop"
        }
    }

    /// The screen a phone frame shows, at its own size in points.
    var screen: CGSize? {
        switch self {
        case .iphone: CGSize(width: 393, height: 852)
        case .pixel: CGSize(width: 412, height: 915)
        case .desktop, .none: nil
        }
    }

    var cornerRadius: CGFloat {
        switch self {
        case .iphone: 44
        case .pixel: 30
        case .desktop: 12
        case .none: 0
        }
    }
}

/// The frame around an artifact in its viewer: its page at full size, or inside a phone or desktop screen.
struct ArtifactDeviceFrame<Content: View>: View {
    let device: ArtifactDevice
    @ViewBuilder var content: Content

    var body: some View {
        if let screen = device.screen {
            content
                .aspectRatio(screen.width / screen.height, contentMode: .fit)
                .clipShape(RoundedRectangle(cornerRadius: device.cornerRadius, style: .continuous))
                .overlay {
                    RoundedRectangle(cornerRadius: device.cornerRadius, style: .continuous)
                        .strokeBorder(.black, lineWidth: 8)
                }
                .overlay(alignment: .top) { camera }
                .padding(12)
        } else if device == .desktop {
            content
                .clipShape(RoundedRectangle(cornerRadius: device.cornerRadius, style: .continuous))
                .overlay {
                    RoundedRectangle(cornerRadius: device.cornerRadius, style: .continuous)
                        .strokeBorder(Palette.border)
                }
                .padding(12)
        } else {
            content
        }
    }

    private var camera: some View {
        Capsule()
            .fill(.black)
            .frame(width: device == .iphone ? 92 : 10, height: device == .iphone ? 26 : 10)
            .padding(.top, 10)
            .allowsHitTesting(false)
    }
}

/// The chrome a card's thumbnail takes from the picked frame: a phone's bezel and notch, or a screen edge.
struct ArtifactDeviceChrome: View {
    let device: ArtifactDevice

    var body: some View {
        if device != .none {
            RoundedRectangle(cornerRadius: corner, style: .continuous)
                .strokeBorder(device == .desktop ? AnyShapeStyle(Palette.border) : AnyShapeStyle(Color.black),
                              lineWidth: device == .desktop ? 1 : 6)
                .overlay(alignment: .top) {
                    if device == .iphone {
                        Capsule().fill(.black).frame(width: 58, height: 16).padding(.top, 5)
                    } else if device == .pixel {
                        Circle().fill(.black).frame(width: 8, height: 8).padding(.top, 6)
                    }
                }
                .allowsHitTesting(false)
        }
    }

    private var corner: CGFloat {
        switch device {
        case .iphone: 18
        case .pixel: 14
        case .desktop: 10
        case .none: 0
        }
    }
}
