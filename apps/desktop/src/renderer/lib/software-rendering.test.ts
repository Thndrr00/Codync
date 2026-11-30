import assert from 'node:assert/strict'
import { test } from 'node:test'
import { draws_on_cpu } from './software-rendering.ts'

test('the software rasterizers of virtual machines and remote desktops count as CPU drawing', () => {
  for (const renderer of [
    'ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)',
    'llvmpipe (LLVM 15.0.7, 256 bits)',
    'Mesa softpipe',
    'lavapipe',
    'Microsoft Basic Render Driver',
  ]) assert.equal(draws_on_cpu(renderer), true, renderer)
})

test('a real GPU and an unknown renderer count as hardware drawing', () => {
  for (const renderer of [
    'ANGLE (Apple, ANGLE Metal Renderer: Apple M3 Pro, Unspecified Version)',
    'ANGLE (NVIDIA, NVIDIA GeForce RTX 4090 Direct3D11 vs_5_0 ps_5_0, D3D11)',
    'Intel(R) UHD Graphics 630',
    '',
    null,
    undefined,
  ]) assert.equal(draws_on_cpu(renderer), false, String(renderer))
})
