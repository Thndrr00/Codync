import CodyncKit
import Observation
import PencilKit
import SwiftUI
import UIKit

/// The artifact under a PencilKit sheet: the viewer's snapshot as the background, then strokes from an Apple Pencil or
/// a finger. "Add comment" exports the two together as a PNG and attaches it to a comment's `shot`.
struct ArtifactInkOverlay: View {
    let background: UIImage?
    let onCancel: () -> Void
    /// The note to attach, and the PNG for the comment's `shot`.
    let onSubmit: (String, Data) -> Void

    @State private var canvas = ArtifactInkCanvas()
    @State private var note = ""
    @State private var hasInk = false
    @State private var sending = false
    @State private var error: String?
    @FocusState private var writing: Bool

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 8) {
                IconButton("Cancel drawing", systemImage: "xmark") { onCancel() }
                Spacer(minLength: 0)
                Text("Annotate")
                    .font(.body.weight(.semibold))
                    .foregroundStyle(Palette.text)
                Spacer(minLength: 0)
                if sending {
                    Spinner(size: 20).frame(width: 36, height: 36)
                } else {
                    IconButton("Add comment", systemImage: "checkmark") { submit() }
                        .disabled(!hasInk)
                }
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 8)

            GeometryReader { geo in
                ZStack {
                    if let background {
                        Image(uiImage: background)
                            .resizable()
                            .frame(width: geo.size.width, height: geo.size.height)
                    } else {
                        Palette.background
                    }
                    ArtifactInkCanvasView(canvas: canvas, hasInk: $hasInk)
                        .frame(width: geo.size.width, height: geo.size.height)
                }
                .clipShape(UnevenRoundedRectangle(cornerRadii: .init(topLeading: 14, topTrailing: 14)))
            }
            .overlay(alignment: .topLeading) {
                if error != nil {
                    Text(L10n.tr("Couldn't add the comment."))
                        .font(.caption)
                        .foregroundStyle(Palette.danger)
                        .padding(8)
                }
            }

            VStack(spacing: 10) {
                TextField("What to change here", text: $note, axis: .vertical)
                    .lineLimit(1...3)
                    .textFieldStyle(.plain)
                    .focused($writing)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 10)
                    .background(Palette.surface, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                HStack(spacing: 10) {
                    Button("Clear") { canvas.view.drawing = PKDrawing(); hasInk = false }
                        .buttonStyle(.secondary)
                        .disabled(!hasInk)
                    Spacer(minLength: 0)
                    Button(sending ? "Adding…" : "Add comment") { submit() }
                        .buttonStyle(.primary)
                        .disabled(sending || !hasInk)
                }
            }
            .padding(14)
            .background(Palette.background)
        }
        .background(Palette.background)
        .onChange(of: note) { _, _ in error = nil }
    }

    private func submit() {
        guard !sending, hasInk else { return }
        let size = canvas.view.bounds.size
        guard let png = ArtifactInk.png(background: background, drawing: canvas.view.drawing, size: size) else {
            error = "Couldn't add the comment."
            return
        }
        sending = true
        writing = false
        onSubmit(note.trimmingCharacters(in: .whitespacesAndNewlines), png)
        sending = false
    }
}

/// The drawing surface itself; its tool picker floats over the artifact as it does in Notes.
private struct ArtifactInkCanvasView: UIViewRepresentable {
    let canvas: ArtifactInkCanvas
    @Binding var hasInk: Bool

    func makeCoordinator() -> Coordinator { Coordinator(hasInk: $hasInk) }

    func makeUIView(context: Context) -> PKCanvasView {
        canvas.view.delegate = context.coordinator
        canvas.view.drawingPolicy = .anyInput
        canvas.view.backgroundColor = .clear
        canvas.view.isOpaque = false
        canvas.view.tool = PKInkingTool(.pen, color: .label, width: 4)
        context.coordinator.picker.setVisible(true, forFirstResponder: canvas.view)
        DispatchQueue.main.async { canvas.view.becomeFirstResponder() }
        return canvas.view
    }

    func updateUIView(_ view: PKCanvasView, context: Context) {
        let ink = !view.drawing.strokes.isEmpty
        if ink != hasInk { hasInk = ink }
    }

    @MainActor final class Coordinator: NSObject, PKCanvasViewDelegate {
        let picker = PKToolPicker()
        private let hasInk: Binding<Bool>

        init(hasInk: Binding<Bool>) {
            self.hasInk = hasInk
        }

        func canvasViewDrawingDidChange(_ canvasView: PKCanvasView) {
            hasInk.wrappedValue = !canvasView.drawing.strokes.isEmpty
        }

        func canvasViewDidEndUsingTool(_ canvasView: PKCanvasView) {
            hasInk.wrappedValue = !canvasView.drawing.strokes.isEmpty
        }
    }
}

/// The live canvas and its drawing, kept across SwiftUI updates.
@MainActor @Observable
final class ArtifactInkCanvas {
    let view = PKCanvasView()
}

private enum ArtifactInk {
    /// The host keeps a comment's shot at 512 KiB decoded (`MAX_SHOT`).
    static let maxBytes = 512 * 1024

    /// The artifact snapshot with the strokes on top, as PNG, under the host's size cap.
    @MainActor static func png(background: UIImage?, drawing: PKDrawing, size: CGSize) -> Data? {
        guard size.width > 1, size.height > 1 else { return nil }
        var scale = min(1.0, 1200 / max(size.width, size.height))
        for _ in 0..<4 {
            let target = CGSize(width: max(1.0, (size.width * scale).rounded()), height: max(1.0, (size.height * scale).rounded()))
            let image = render(background: background, drawing: drawing, source: size, target: target)
            if let data = image.pngData(), data.count <= maxBytes { return data }
            scale *= 0.72
        }
        return nil
    }

    @MainActor private static func render(background: UIImage?, drawing: PKDrawing, source: CGSize, target: CGSize) -> UIImage {
        let format = UIGraphicsImageRendererFormat.default()
        format.scale = 1
        format.opaque = true
        return UIGraphicsImageRenderer(size: target, format: format).image { context in
            UIColor.white.setFill()
            context.fill(CGRect(origin: .zero, size: target))
            background?.draw(in: CGRect(origin: .zero, size: target))
            let strokes = drawing.image(from: CGRect(origin: .zero, size: source), scale: 1)
            strokes.draw(in: CGRect(origin: .zero, size: target))
        }
    }
}
