<p align="center"><img src="images/banner-vi.png" alt="HiTechCloud Sender cho Rust web"></p>

# Showcase: HiTechCloud Sender cho Rust web

[English](SHOWCASE.md) · **Tiếng Việt** · [Về README](../../README.vi.md)

Extractor webhook HiTechCloud Sender đã kiểm chữ ký cho axum và actix-web.

Tải về: [PowerPoint](hitechcloud-sender-rust-web-vi.pptx) · [PDF](hitechcloud-sender-rust-web-vi.pdf)

## Kiểm webhook, chỉ viết một lần

| Trước đây | Với dự án này |
| --- | --- |
| Địa chỉ bị trả thư vẫn được gửi tiếp hàng tuần | Sự kiện trả thư tới handler và địa chỉ được đánh dấu |
| Handler nào cũng phải nhớ kiểm chữ ký | Kiểu của tham số đã nói lên rằng chữ ký được kiểm |
| Client API bị tạo lại trong từng handler | Một client dùng chung, lấy ra ở nơi cần |

## Webhook gửi thư trong Rust

<img src="images/features-vi.png" alt="Extractor đã kiểm; Sự kiện có kiểu; axum và actix-web; Client dùng chung; Lỗi dạng JSON; Verifier tự tạo">

## Đường đi của một webhook

<img src="images/flow-vi.png" alt="Có sự kiện → Extractor kiểm tra → Handler chạy → Yêu cầu sai bị chặn">

## Crate, feature và tệp

| Thành phần | Nhiệm vụ |
| --- | --- |
| hitechcloud-sender-web | Crate này, bản 0.1 trên crates.io |
| feature axum | Layer và extractor cho axum 0.8 |
| feature actix | App data và extractor cho actix-web 4 |
| hitechcloud-core | Nền chung: cấu hình, trait verifier và phản hồi lỗi |
| hitechcloud-sender | Crate SDK có client API và verify_webhook |
| examples/ | axum.rs và actix.rs, đều chạy được |

## Nhận sự kiện đầu tiên

1. Thêm crate kèm feature axum hoặc actix
2. Đặt HITECHCLOUD_SENDER_WEBHOOK_SECRET
3. Thêm layer webhook và một route
4. Gửi thử một webhook từ cổng quản lý

```bash
# in your project
cargo add hitechcloud-sender-web --features axum
#   use --features actix for actix-web

# run the example from a clone of this repository
export HITECHCLOUD_SENDER_WEBHOOK_SECRET=...
cargo run --example axum --features axum
```

## Trước khi chạy thật

- **Trả lời nhanh.** Hãy đưa việc chậm vào hàng đợi: nhiều thư nghĩa là nhiều sự kiện dồn dập
- **Tham số cuối với axum.** Extractor đọc thân yêu cầu nên phải là tham số cuối cùng của handler
- **Phiên bản 0.1.** API còn có thể thay đổi: giữ yêu cầu phiên bản ở 0.1 và đọc nhật ký thay đổi

## Xem trước bài giới thiệu

[<img src="images/deck-vi.png" alt="Xem trước bài giới thiệu">](hitechcloud-sender-rust-web-vi.pdf)
