fn main() {
    // Эксперимент 1: Переполнение u8 (демонстрация)
    let x: u8 = 255;
    let y = x.wrapping_add(1);
    println!("1. Переполнение u8: 255 + 1 = {}", y);

    // Эксперимент 2: Точность дробей
    let f32_sum = 0.1f32 + 0.2f32;
    let f64_sum = 0.1f64 + 0.2f64;
    println!("2. f32: 0.1 + 0.2 = {}", f32_sum);
    println!("   f64: 0.1 + 0.2 = {}", f64_sum);

    // Эксперимент 3: Размеры типов
    use std::mem::size_of;
    println!("3. Размеры типов:");
    println!("   u8: {} байт", size_of::<u8>());
    println!("   u32: {} байт", size_of::<u32>());
    println!("   i64: {} байт", size_of::<i64>());
    println!("   f32: {} байт", size_of::<f32>());
    println!("   bool: {} байт", size_of::<bool>());
    println!("   (u8, u32): {} байт", size_of::<(u8, u32)>());

    // * Вычитание из 0u8
    let zero: u8 = 0;
    let result = zero.wrapping_sub(1);
    println!("* 0u8 - 1 = {}", result);
}
