# Monitor Brightness Control

Ứng dụng Windows điều khiển độ sáng và độ tương phản màn hình thông qua DDC/CI.

## Tính năng

- Tự động phát hiện màn hình DDC/CI và điều chỉnh riêng từng màn hình bằng chuột.
- Nút brightness nhanh, nút áp dụng cho tất cả màn hình, lưu tên màn hình và vị trí cửa sổ.
- Phím tắt cho màn hình chính:
  - `Ctrl + Page Up`: tăng sáng 5%.
  - `Ctrl + Page Down`: giảm sáng 5%.
  - `Alt + Page Up`: tăng tương phản 5%.
  - `Alt + Page Down`: giảm tương phản 5%.
- Hỗ trợ phím brightness chuẩn của Windows.
- Chạy GUI không mở CMD/console; icon được nhúng vào `.exe`.

## DDC/CI và hiệu năng

- Khi bật `Auto-detect`, ứng dụng kiểm tra màn hình mỗi 10 giây để phát hiện cắm/rút.
- Mỗi lần scan chỉ đọc thông tin, không tự ghi lại brightness/contrast.
- DDC/CI chỉ được ghi khi người dùng kéo slider, bấm nút hoặc dùng phím tắt.
- Worker nền gom các lệnh slider đang chờ và ưu tiên giá trị mới nhất.

## Yêu cầu

- Windows 10/11 64-bit.
- Màn hình và đường truyền hỗ trợ DDC/CI; DDC/CI phải được bật trong OSD.

Dock, KVM, HDMI adapter hoặc USB-C adapter có thể chặn DDC/CI.

## Chạy bản đã build

File chạy:

```text
target\\release\\monitor-brightness-control.exe
```

Có thể copy riêng file `.exe` sang máy Windows khác và double-click để chạy; không cần cài Rust hoặc runtime riêng. Khả năng điều khiển vẫn phụ thuộc DDC/CI và driver trên máy đích.

## Build từ source

Cần Rust stable và Visual Studio Build Tools với workload C++ Windows.

```powershell
cd "E:\Script\rust\monitor brightness control"
cargo build --release
```

Kiểm tra source:

```powershell
cargo fmt --all
cargo check --release
```

## Sử dụng

1. Mở `monitor-brightness-control.exe`.
2. Chờ phát hiện màn hình.
3. Dùng slider, nút nhanh hoặc phím tắt.
4. Bấm Refresh sau khi cắm/rút màn hình.

Có thể tắt `Auto-detect` trong Settings nếu không cần scan định kỳ. Khi tắt, ứng dụng chỉ scan lúc khởi động hoặc khi bấm Refresh.

## Màn hình chính

Ứng dụng lấy primary monitor từ Windows rồi đối chiếu với ID DDC/CI. Phím tắt chỉ tác động lên primary monitor. Nếu driver không trả ID khớp, ứng dụng dùng màn hình DDC đầu tiên làm fallback.

## Xử lý lỗi

- Bật DDC/CI trong menu OSD.
- Kết nối trực tiếp với GPU nếu có thể.
- Thử bỏ dock, KVM hoặc adapter trung gian.
- Đổi cáp HDMI/DisplayPort/USB-C.
- Bấm Refresh sau khi thay đổi kết nối.

Ứng dụng không dùng overlay giả lập độ sáng; nếu DDC/CI không hoạt động thì màn hình không bị thay đổi ngoài ý muốn.

## Cấu trúc project

```text
src/
  main.rs          # giao diện egui và trạng thái ứng dụng
  ddc_worker.rs    # phát hiện màn hình và gửi lệnh DDC/CI
  keyboard.rs      # global hotkey và primary monitor
  icon.ico         # icon ứng dụng
build.rs           # nhúng icon và metadata Windows
Cargo.toml         # dependencies và cấu hình release
```

## License

Copyright (c) 2026 noahdaniels. All rights reserved unless a separate license is added.

