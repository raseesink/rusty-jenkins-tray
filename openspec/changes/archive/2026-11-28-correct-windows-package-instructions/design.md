## Context

The shipping Windows renderer is Wgpu and the local release script builds the static-CRT MSVC package before testing the extracted executable. The Windows packager embeds a fixed README with Windows line endings.

## Decisions

- Correct the embedded README and the Windows section of the packaging guide together. Describe a compatible Wgpu adapter without promising support for every driver or machine.
- Preserve the archive's entry names, runtime bytes, manifest contract and reproducibility within the updated version of the packager.
- Test the README from a generated archive and keep the existing digest and extraction assertions.

## Verification

Exercise the local archive and release fixtures. Record earlier native Windows acceptance separately from source checks for this revision.
