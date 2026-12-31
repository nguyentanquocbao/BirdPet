# BirdPet

BirdPet là ứng dụng thú cưng trên màn hình Windows, viết bằng Rust và Win32. Các nhân vật có thể đi dọc viền màn hình hoặc di chuyển tự do giữa các cửa sổ.

[![Cá bơi dọc viền màn hình trong kịch bản Đại dương của BirdPet](media/birdpet-ocean.gif)](media/birdpet-ocean.mp4)

[▶ Xem video Đại dương trên desktop (MP4, 6 giây)](media/birdpet-ocean.mp4) · [Tải BirdPet cho Windows](https://github.com/nguyentanquocbao/BirdPet/releases/latest)

## Sử dụng

Chạy `bird_pet.exe`, sau đó nhấp chuột phải vào biểu tượng BirdPet ở khay hệ thống.

- **Kịch bản** gồm Rừng, Trang trại, Cyberpunk, Đại dương, Nghĩa địa, Đồng cỏ, Không gian, Vùng tuyết, Bãi biển.
- **Số lượng** cho phép chọn từ 1 đến 15 nhân vật hoặc bật **Ngẫu nhiên nhiều loài**.
- **Chế độ** cho phép giới hạn nhân vật trong viền màn hình hoặc để chúng di chuyển tự do.

Ứng dụng lưu cài đặt tại `%LOCALAPPDATA%\BirdPetPublic\settings.txt`.

## Biên dịch trên Windows

Cài Rust và bộ công cụ biên dịch C++ của Visual Studio Build Tools kèm Windows SDK. Mở PowerShell tại thư mục dự án và chạy các lệnh sau.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\bird_pet.exe
```

## Giấy phép

BirdPet được phát hành theo [giấy phép MIT](LICENSE).
