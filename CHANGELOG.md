# Changelog

## [0.2.2]

### Dependencies

- [`51b0b72`](https://github.com/nimuo/tebiki/commit/51b0b725f30cfa2ce55862c6f783d0cd0e1bd08d) Update `nimuo` to `1.0.1` for faster lossless PNG encoding. Menu PNGs may be larger.

## [0.2.1]

### Enhancements

- [`1c84ad4`](https://github.com/nimuo/tebiki/commit/1c84ad4d211fa300bd83b0b6d7e8373592eebfcc) Make command names, aliases, and descriptions larger and add more space above descriptions. Remove the footer divider and add soft directional lighting to the default backgrounds in both themes.

## [0.2.0]

### New Features

- [`0ecb6b4`](https://github.com/nimuo/tebiki/commit/0ecb6b4da1fb73ddbe4a60545b996683af3d43ad) Introduce `menu()`, `group()`, and `command()` to build bot command menus with descriptions, aliases, and icons. Use `Menu::render()` to generate an image with configurable columns, light or dark themes, and custom backgrounds.
