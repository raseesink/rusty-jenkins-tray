## Why

The Windows portable ZIP and packaging guide still describe an OpenGL startup prerequisite and a CI release build. The Windows desktop uses Wgpu, and releases are built locally.

## What Changes

Correct the requirements in the README users extract from the ZIP and align the packaging guide with the current release scripts.

## Capabilities

### New Capabilities

### Modified Capabilities

- `windows-portable-package`: Describe the current Windows graphics and runtime prerequisites in the distributed instructions.

## Impact

The packaged README changes, which changes reproducible ZIP bytes for a given executable relative to older packager versions.
