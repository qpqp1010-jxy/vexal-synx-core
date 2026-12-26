// 创建一个包含非法 UTF-8 字节的文件
function create_invalid_utf8() {
    const fs = require('fs');
    const bytes = [0x00, 0x80, 0xFF, 0xFE, 0x00];
    fs.writeFileSync('examples/test_invalid_utf8.synx', Buffer.from(bytes));
}
create_invalid_utf8();
