// 다음 내용을 확인하는 퀴즈입니다.
// - 제네릭
// - 트레이트
//
// 가상의 마법 학교에 Rust로 작성된 새 성적표 생성 시스템이 있습니다! 현재 시스템은
// 학생의 성적을 숫자(예: 1.0 -> 5.5)로 나타내는 성적표만 만들 수 있습니다. 하지만
// 학교는 문자 성적(A+ -> F-)도 발급하므로 두 종류의 성적표를 모두 출력해야 합니다!
//
// 숫자 성적표뿐 아니라 문자 성적표도 지원하도록 `ReportCard` 구조체와 impl 블록의
// 코드를 알맞게 변경하세요.

// TODO: 위에서 설명한 대로 구조체를 수정하세요.
struct ReportCard {
    grade: f32,
    student_name: String,
    student_age: u8,
}

// TODO: 위에서 설명한 대로 impl 블록을 수정하세요.
impl ReportCard {
    fn print(&self) -> String {
        format!(
            "{} ({}) - achieved a grade of {}",
            &self.student_name, &self.student_age, &self.grade,
        )
    }
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_numeric_report_card() {
        let report_card = ReportCard {
            grade: 2.1,
            student_name: "Tom Wriggle".to_string(),
            student_age: 12,
        };
        assert_eq!(
            report_card.print(),
            "Tom Wriggle (12) - achieved a grade of 2.1",
        );
    }

    #[test]
    fn generate_alphabetic_report_card() {
        let report_card = ReportCard {
            grade: "A+",
            student_name: "Gary Plotter".to_string(),
            student_age: 11,
        };
        assert_eq!(
            report_card.print(),
            "Gary Plotter (11) - achieved a grade of A+",
        );
    }
}
