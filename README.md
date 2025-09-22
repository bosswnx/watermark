### exif_watermark

一个用于批量（或单个）图片添加拍摄日期文字水印的命令行工具。程序会从图片 EXIF 信息中读取拍摄时间（优先 `DateTimeOriginal`，退化到 `DateTime`），提取年月日，作为水印内容（如 `2024-05-01`）。若不存在 EXIF 拍摄时间，则使用 `Unknown Date`。

---

## 安装与构建

- 安装 Rust（建议通过 `rustup`），确保可用 `cargo`。
- 在项目根目录执行：

```bash
cargo build --release
```

构建完成后，可执行文件位于：`target/release/exif_watermark`。

也可直接运行（省去安装到 PATH 的步骤）：

```bash
cargo run --release -- [参数...]
```

---

## 基本用法

处理一个目录中的所有图片（包含子目录）：

```bash
cargo run --release -- \
  --path /path/to/images \
  --font /path/to/font.ttf \
  --size 36 \
  --color FFFFFFAA \
  --position bottom-right \
  --margin 24
```

处理单个图片文件：

```bash
cargo run --release -- \
  --path /path/to/image.jpg \
  --font /path/to/font.ttf
```

使用已构建的二进制：

```bash
./target/release/exif_watermark \
  --path /path/to/images \
  --font /path/to/font.ttf
```

---

## 参数说明

- **--path, -p PATH**: 指定图片文件或包含图片的目录。若为目录，会递归处理其中所有支持的图片文件。
- **--font, -f TTF_PATH**: 指定 TrueType 字体文件路径（.ttf）。必须提供。
- **--size, -s NUMBER**: 字体像素大小。默认 `32`。
- **--color, -c HEX**: 文本颜色，十六进制 RGB 或 RGBA：
  - `RRGGBB`（如 `FF0000` 为不透明红色，透明度默认 255）
  - `RRGGBBAA`（如 `FF000080` 为 50% 透明红色）
  - 默认值为 `FFFFFFFF`（白色，不透明）。
- **--position, -p POSITION**: 水印位置，支持以下取值（不区分大小写）：
  - `top-left`
  - `top-right`
  - `bottom-left`
  - `bottom-right`（默认）
  - `center`
- **--margin NUMBER**: 与边缘的像素间距。默认 `16`。

---

## 输出位置与命名

- 若输入路径是目录：
  - 在该目录下创建子目录：`<原目录名>_watermark`。
  - 遍历原目录的层级结构，将生成的带水印图片按相同结构写入该子目录。
- 若输入路径是单个文件：
  - 目标目录为该文件所在目录下的子目录：`<所在目录名>_watermark`。
  - 新图片与原图片同名，保存在上述子目录中。

示例：

```
/photos
  ├── a.jpg
  └── trip/
      └── b.png

输出：
/photos/photos_watermark
  ├── a.jpg
  └── trip/
      └── b.png
```

---

## 支持的图片格式

- `jpg`, `jpeg`, `png`, `bmp`, `tif`, `tiff`

---

## 注意事项

- 字体文件必须为 TrueType (`.ttf`)；若字体不支持所需字符，可能无法正确渲染。
- 若图片缺少 EXIF 拍摄时间，将使用 `Unknown Date` 作为水印文本。
- 颜色为 RGBA 时，建议透明度 `AA` 在 `40` 到 `C0` 之间以获得更佳显示效果（16 进制）。
- 处理大量图片时请预留足够磁盘空间；输出与输入文件大小级别相近。

---

## 示例

- 右下角，白色 80% 透明，字号 40：

```bash
cargo run --release -- \
  --path /data/camera-roll \
  --font /usr/share/fonts/truetype/dejavu/DejaVuSans.ttf \
  --size 40 \
  --color FFFFFFFF \
  --position bottom-right \
  --margin 32
```

- 居中，红色半透明（50%），字号 72：

```bash
cargo run --release -- \
  --path /data/one.jpg \
  --font ./fonts/MyFont.ttf \
  --size 72 \
  --color FF000080 \
  --position center
```


