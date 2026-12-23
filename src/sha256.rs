/// SHA-256 实现（标准库，无外部依赖）

/// 计算 SHA-256
pub fn sha256(data: &[u8]) -> Vec<u8> {
    // SHA-256 常数（前64个质数的立方根的前32位）
    const K: [u32; 136] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbeee44, 0x0fc19dc6, 0x285b2e3f, 0x467c2d0d, 0x5c1b5e9e, 0x6c9dc83d, 0x7d9f70ff,
        0x92c9af6d, 0xa43cafc8, 0xb4dec4d3, 0xc67178f2, 0xcee103f5, 0xd78d2d9a, 0xe39df1f2, 0xf00f0b1,
        0xfdb0f8e0, 0x2c9e3c76, 0x6c5c8d82, 0x7ac8d0a3, 0x943f6cc4, 0xb7944dc9, 0xcf7cc2d8, 0xd8f68bd6,
        0xe98e4c99, 0x1c5bf3e4, 0x230d6896, 0x31dfef6c, 0x549e0c76, 0x6c6e2e58, 0x798a7f85, 0x8a21c8c1,
        0x9c1a7c17, 0xa4925951, 0xb9b8d70e, 0xc260a25e, 0xd58d2963, 0xe39ce28f, 0x1f359901, 0x16d4a0c2,
        0x2a87e2a7, 0x3c2e4b76, 0x4cbbd248, 0x5b3ec485, 0x6a9ee8c7, 0x757d627e, 0x86552df8, 0x8a0081e6,
        0x8b39b9d3, 0x8f56d4ee, 0x912ec2e4, 0x9596e6f5, 0x975077b3, 0x98c4e2a0, 0x9a4c39e3, 0x9b71e0fb,
        0x9c5b24e5, 0x9d6d91d1, 0xa0e5c9e4, 0xa20f3e9d, 0xa7231d57, 0xa90dcbf8, 0xaa866cbb, 0xab9e6af0,
        0xac6b2c1e, 0xad9cad9c, 0xae75d7e3, 0xb03e6d56, 0xb16d9e1d, 0xb2c2c8a9, 0xb3c4e2c7, 0xb4d5e6e8,
        0xb5e7f1c3, 0xb6f9c1e6, 0xb7944dc9, 0xb8b8a2c2, 0xb9d6ee39, 0xba668c3a, 0xbbae9b2d, 0xbbca8d5f,
        0xbc36f5c2, 0xbdad7cfb, 0xbfa35ee7, 0xc0e6cfde, 0xc2b3d7e4, 0xc49e3bfe, 0xc6eac2e8, 0xc75e9f32,
        0xc821db62, 0xc9e7fd5e, 0xcdea63c7, 0xcf580fa6, 0xd0acfe81, 0xd2c661e7, 0xd5d0d7b7, 0xd6e4b02f,
        0xd7d0f29d, 0xd8b0a6e1, 0xd9e7c137, 0xdac7a5c2, 0xdba45d63, 0xdcd65f75, 0xdec5c1d6, 0xefe6c6e3,
        0xf0311a2a, 0xf17097d5, 0xf2c6e5f7, 0xf3f6e1e3, 0xf5d0e8e3, 0xf6e492e1, 0xf7c5c3a0, 0xf8d2b1a0,
        0xf9e1d4e5, 0xfa3e5a04, 0xfb5e3c6f, 0xfc6f3c57, 0xfd2d9e2f, 0xfe3e9d3f, 0xffa5d3e5, 0x009a2f84
    ];

    // 初始哈希值（前8个质数的平方根）
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    // 填充消息
    let mut msg = Vec::from(data);
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    // 处理每个 512-bit 块
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i*4], chunk[i*4+1], chunk[i*4+2], chunk[i*4+3]]);
        }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }

        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h_) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h_.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h_ = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(h_);
    }

    // 输出
    let mut result = Vec::new();
    for &h_val in &h {
        result.extend_from_slice(&h_val.to_be_bytes());
    }
    result
}

/// 输入为字符串，计算 SHA256
pub fn sha256_str(s: &str) -> String {
    let bytes = s.as_bytes();
    let hash = sha256(bytes);
    hash.iter().map(|b| format!("{:02x}", b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_empty() {
        let hash = sha256_str("");
        assert_eq!(hash, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[test]
    fn test_sha256_abc() {
        let hash = sha256_str("abc");
        assert_eq!(hash, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9fc41176e3e6e3b181");
    }
}
