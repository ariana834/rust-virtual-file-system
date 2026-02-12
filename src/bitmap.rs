pub fn is_set(bitmap: &[u8], bit: usize) -> bool {
    let byte = bit / 8;
    let offset = bit % 8;
    if byte >= bitmap.len() {
        return false;
    }
    (bitmap[byte] & (1 << offset)) != 0
}
pub fn set(bitmap: &mut [u8], bit: usize) {
    let byte = bit / 8;
    let offset = bit % 8;
    if byte < bitmap.len() {
        bitmap[byte] |= 1 << offset;
    }
}

pub fn clear(bitmap: &mut [u8], bit: usize) {
    let byte = bit / 8;
    let offset = bit % 8;
    if byte < bitmap.len() {
        bitmap[byte] &= !(1 << offset);
    }
}

pub fn find_free(bitmap: &[u8], max_bits: usize) -> Option<usize> {
    (0..max_bits).find(|&bit| !is_set(bitmap, bit))
}
