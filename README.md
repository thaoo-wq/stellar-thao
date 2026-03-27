# Split Bill dApp - Soroban Smart Contract

## 💡 Giới thiệu dự án
**Split Bill** là một ứng dụng phi tập trung (dApp) chạy trên mạng lưới Blockchain Stellar, sử dụng nền tảng hợp đồng thông minh **Soroban**. 
Ứng dụng này giải quyết bài toán quen thuộc: "Một người trả tiền trước cho cả nhóm, những người còn lại sẽ chia tiền và trả lại một cách minh bạch, tự động và sòng phẳng".

Bằng cách sử dụng Blockchain, dữ liệu về việc ai đã trả tiền, ai còn nợ được lưu trữ công khai và không thể gian lận, giúp quá trình thanh toán trở nên đáng tin cậy.

## 🚀 Các tính năng chính (Core Features)
1. **Tạo hóa đơn (Create Bill):** Người trả tiền trước (Payer) có thể tạo một hóa đơn mới, nhập tổng số tiền và danh sách địa chỉ ví của những người bạn (Debtors).
2. **Tự động chia tiền:** Hợp đồng thông minh sẽ tự động tính toán và chia đều số tiền phụ phí cho từng người nợ trong danh sách.
3. **Thanh toán trực tiếp lưu vết On-chain (Pay Bill):** Người nợ tương tác với hợp đồng để trả lại phần tiền của mình bằng Token (VD: USDC, XLM). Tiền sẽ được gửi thẳng vào ví của Payer, và trạng thái nợ của họ sẽ được xóa tự động.
4. **Kiểm tra trạng thái nợ (Check Debt):** Bất kỳ ai cũng có thể tra cứu số tiền mình còn nợ thông qua mạng lưới.
   
## 👩‍💻 Thông tin Tác giả
- **Phát triển bởi:** Nguyễn Thị Thu Thảo
- **Đơn vị công tác/Học tập:** Sinh viên Đại học Kinh tế Đà Nẵng (DUE)
- **Học kỳ:** Kỳ 6

---
*Dự án được xây dựng với mục tiêu học tập và nghiên cứu các ứng dụng thực tế ứng dụng Blockchain vào đời sống.*
