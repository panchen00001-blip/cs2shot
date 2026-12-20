//! 将 CS 开头的 46 字符 CS2 准星分享码转换为多行 CFG 文本。
//! 字节布局参考 https://github.com/akiver/csgo-sharecode/blob/main/doc/code_layout.md#crosshair-cs2-v1
use std::io;

const ALPHABET: &[u8] = b"ABCDEFGHJKLMNOPQRSTUVWXYZabcdefhijkmnopqrstuvwxyz23456789";

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned())
}

// 先将分享码还原为固定的 32 字节，再读取每个字段。
fn decode_bytes(code: &str) -> io::Result<[u8; 32]> {
    let code = code.trim().trim_start_matches('\u{feff}');
    let digits = code
        .strip_prefix("CS")
        .filter(|s| s.len() == 44 && s.is_ascii())
        .ok_or_else(|| invalid("需要 CS 开头、总长 46 个字符的新版准星代码"))?;

    let mut bytes = [0u8; 32];
    // 分享码把最低位写在前面。反向遍历，每轮计算 旧值 × 57 + 当前数字。
    // 结果最多占 256 位，用 32 个字节逐个保存，超过 255 的部分向高位进位。
    for ch in digits.bytes().rev() {
        let digit = ALPHABET
            .iter()
            .position(|&c| c == ch)
            .ok_or_else(|| invalid("准星代码含有无效字符"))?;
        let mut carry = digit as u16;
        for byte in bytes.iter_mut().rev() {
            let value = u16::from(*byte) * 57 + carry;
            *byte = (value % 256) as u8;
            carry = value / 256;
        }
        if carry != 0 {
            return Err(invalid("准星代码超出 32 字节范围"));
        }
    }

    // 第 0 个字节保存其他 31 个字节之和的低 8 位。
    let checksum = bytes[1..].iter().copied().fold(0u8, u8::wrapping_add);
    if checksum != bytes[0] {
        return Err(invalid("准星代码校验失败，请检查是否复制完整"));
    }
    if bytes[1] != 1 {
        return Err(invalid("暂不支持这个版本的准星代码"));
    }
    Ok(bytes)
}

/// 输入一行分享码，返回可打印或用 std::fs::write 保存的 CFG 文本。
pub fn crosshair_code_to_config(cross_code: &str) -> io::Result<String> {
    let bytes = decode_bytes(cross_code)?;

    // 同一字节可存放多个选项。& 取出指定的位，>> 将它们移到最低位。
    let flags = bytes[4];
    let style = flags & 0b0001_1111;
    let recoil = (flags >> 5) & 1;
    let dot = (flags >> 6) & 1;
    let t_style = (flags >> 7) & 1;

    let red = bytes[5];
    let green = bytes[6];
    let blue = bytes[7];
    let alpha = bytes[8];
    let outline_red = bytes[9];
    let outline_green = bytes[10];
    let outline_blue = bytes[11];
    let outline_alpha = bytes[12];

    let thickness = (bytes[13] & 0b0011_1111).min(32);
    let outline = (bytes[13] >> 6).min(2);
    // 间隙可以为负数，所以这里使用有符号的 i16。
    let gap = i16::from_le_bytes([bytes[14], bytes[15]]).clamp(-3840, 3840);
    let length = bytes[16];
    let spread = bytes[17];
    let screen_height = u16::from_le_bytes([bytes[2], bytes[3]]).max(240);

    // 这 4 个字节一起保存动态准星和瞄准镜选项。
    let packed = u32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
    let split_distance = packed & 127;
    let inner_alpha = ((packed >> 7) & 127).min(100) as f32 / 100.0;
    let outer_alpha = (((packed >> 14) & 127) + 30).min(100) as f32 / 100.0;
    let split_ratio = ((packed >> 21) & 127).min(100) as f32 / 100.0;
    let scope_color = (packed >> 28) & 1;
    let scope_scale = (f32::from(bytes[22]) + 10.0).min(200.0) / 100.0;

    if style > 9 {
        return Err(invalid("暂不支持这个准星样式"));
    }

    // 尺寸命令会更新参考分辨率，因此把屏幕高度放在最后。
    Ok(format!(
        "cl_crosshairstyle {style}
        cl_crosshair_length {length}
        cl_crosshair_thickness {thickness}
        cl_crosshair_gap {gap}
        cl_crosshaircolor_r {red}
        cl_crosshaircolor_g {green}
        cl_crosshaircolor_b {blue}
        cl_crosshaircolor_a {alpha}
        cl_crosshair_drawoutline {outline}
        cl_crosshairoutline_r {outline_red}
        cl_crosshairoutline_g {outline_green}
        cl_crosshairoutline_b {outline_blue}
        cl_crosshairoutline_a {outline_alpha}
        cl_crosshairdot {dot}
        cl_crosshair_t {t_style}
        cl_crosshair_recoil {recoil}
        cl_crosshair_dynamic_spread_limit {spread}
        cl_crosshair_dynamic_splitdist {split_distance}
        cl_crosshair_dynamic_splitalpha_innermod {inner_alpha:.2}
        cl_crosshair_dynamic_splitalpha_outermod {outer_alpha:.2}
        cl_crosshair_dynamic_maxdist_splitratio {split_ratio:.2}
        cl_ironsight_dot_scale {scope_scale:.2}
        cl_ironsight_usecrosshaircolor {scope_color}
        cl_crosshair_screen_height {screen_height}
        "
    ))
}