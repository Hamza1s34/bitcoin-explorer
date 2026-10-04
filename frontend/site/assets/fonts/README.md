# Local fonts

- Inter Variable 4.1, from https://github.com/rsms/inter/tree/v4.1/docs/font-files
- JetBrains Mono Regular 2.304, from https://github.com/JetBrains/JetBrainsMono/tree/v2.304/fonts/webfonts

Both are distributed under SIL OFL 1.1. The corresponding notices are included
as `Inter-LICENSE.txt` and `JetBrainsMono-OFL.txt`.

The shipped WOFF2 files are Latin subsets made with fonttools 4.60.1. They retain
the original font names, copyright and license metadata. Inter is approximately
63 KB and JetBrains Mono 28 KB. System fonts cover characters outside the subsets.

Reproduce from the official release WOFF2 files with `pyftsubset`:

```sh
pyftsubset InterVariable.woff2 --output-file=inter-latin.woff2 --flavor=woff2 --unicodes='U+0000-00FF,U+0131,U+0152-0153,U+02BC,U+02C6,U+02DA,U+02DC,U+2000-206F,U+20AC,U+2122,U+2190-2199,U+2212,U+2215,U+20BF' --layout-features='kern,liga,calt' --name-IDs='0,1,2,3,4,5,6,13,14'
pyftsubset JetBrainsMono-Regular.woff2 --output-file=jetbrains-mono-latin.woff2 --flavor=woff2 --unicodes='U+0000-00FF,U+2000-206F,U+2190-2199,U+20BF' --layout-features='kern,liga,calt' --name-IDs='0,1,2,3,4,5,6,13,14'
```

Subsetting is an asset-preparation step, not a frontend dependency or a required
part of the normal build.
