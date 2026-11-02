use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCode {
  // --- ZAY000xx - ICE (внутренние ошибки компилятора)
  ZAY00001, // Unexpected compiler state
  ZAY00002, // Unimplemented feature hit at runtime

  // --- ZAY01xxx - Синтаксис

  // -- ZAY011xx - Лексер
  ZAY01101, // Неожиданный символ
  ZAY01102, // Незакрытый строковый литерал
  ZAY01103, // Незакрытый блочный комментарий
  ZAY01104, // Целое число переполнено
  ZAY01105, // Float переполнен
  ZAY01106, // Невалидный escape код

  // -- ZAY012xx - Парсер
  ZAY01201, // Неожиданный токен
  ZAY01202, // Незакрытый парный символ
  ZAY01203, // Лишняя запятая
  ZAY01204, // Ожидалось выражение
  ZAY01205, // Размер массива не может быть отрицательным
}

impl fmt::Display for DiagnosticCode {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let code = match self {
      // -- ICE
      Self::ZAY00001 => "ZAY00001",
      Self::ZAY00002 => "ZAY00002",

      // -- Lexer
      Self::ZAY01101 => "ZAY01101",
      Self::ZAY01102 => "ZAY01102",
      Self::ZAY01103 => "ZAY01103",
      Self::ZAY01104 => "ZAY01104",
      Self::ZAY01105 => "ZAY01105",
      Self::ZAY01106 => "ZAY01106",

      // -- Parser
      Self::ZAY01201 => "ZAY01201",
      Self::ZAY01202 => "ZAY01202",
      Self::ZAY01203 => "ZAY01203",
      Self::ZAY01204 => "ZAY01204",
      Self::ZAY01205 => "ZAY01205",
    };

    write!(f, "{code}")
  }
}
