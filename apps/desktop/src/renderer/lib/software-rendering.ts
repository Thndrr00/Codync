/**
 * Whether this window draws with the CPU (OpenBot 0.81.3, `t3-review-transparent-mode`). Virtual
 * machines and remote desktops often use a software OpenGL driver; background blur then shows the
 * text behind menus, popovers and the model picker. The rule is pure so the renderer string is
 * tested without a GPU, and one body attribute turns every frosted floating surface solid.
 */
const CPU_RENDERERS = /swiftshader|llvmpipe|softpipe|lavapipe|basic render driver|software rasterizer|microsoft basic/i

/** Whether a WebGL renderer string names a software rasterizer. */
export function draws_on_cpu(renderer: string | null | undefined): boolean {
  return typeof renderer === 'string' && CPU_RENDERERS.test(renderer)
}

/** The renderer string Chromium reports, or null when WebGL is unavailable. */
export function webgl_renderer(): string | null {
  try {
    const canvas = document.createElement('canvas')
    const context = canvas.getContext('webgl') ?? canvas.getContext('experimental-webgl')
    if (!context || typeof context !== 'object') return null
    const debug = (context as WebGLRenderingContext).getExtension('WEBGL_debug_renderer_info')
    if (!debug) return null
    return (context as WebGLRenderingContext).getParameter(debug.UNMASKED_RENDERER_WEBGL) as string | null
  } catch {
    return null
  }
}

/** Marks the body when this window draws on the CPU; called once when the renderer starts. */
export function mark_software_rendering(renderer: string | null = webgl_renderer()): boolean {
  if (!draws_on_cpu(renderer) || typeof document === 'undefined' || !document.body) return false
  document.body.dataset.render = 'cpu'
  return true
}
