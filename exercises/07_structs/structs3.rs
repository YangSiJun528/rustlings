// 구조체에는 데이터뿐 아니라 로직도 담을 수 있습니다. 이 연습문제에서는
// `Package` 구조체를 정의하고 여기에 연결된 로직을 테스트합니다.

#[derive(Debug)]
struct Package {
    sender_country: String,
    recipient_country: String,
    weight_in_grams: u32,
}

impl Package {
    fn new(sender_country: String, recipient_country: String, weight_in_grams: u32) -> Self {
        if weight_in_grams < 10 {
            // Rust에서 권장하는 에러 처리 방법은 아니지만, 에러 처리는
            // 나중에 배웁니다.
            panic!("무게가 10그램 미만인 소포는 배송할 수 없습니다");
        }

        Self {
            sender_country,
            recipient_country,
            weight_in_grams,
        }
    }

    // TODO: 함수 시그니처에 올바른 반환 타입을 추가하세요.
    fn is_international(&self) {
        // TODO: 이 메서드를 사용하는 테스트를 읽고 언제 국제 배송으로
        // 간주하는지 알아내세요.
    }

    // TODO: 함수 시그니처에 올바른 반환 타입을 추가하세요.
    fn get_fees(&self, cents_per_gram: u32) {
        // TODO: 배송 요금을 계산하세요.
    }
}

fn main() {
    // 원한다면 여기서 코드를 실험해 보세요.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn fail_creating_weightless_package() {
        let sender_country = String::from("Spain");
        let recipient_country = String::from("Austria");

        Package::new(sender_country, recipient_country, 5);
    }

    #[test]
    fn create_international_package() {
        let sender_country = String::from("Spain");
        let recipient_country = String::from("Russia");

        let package = Package::new(sender_country, recipient_country, 1200);

        assert!(package.is_international());
    }

    #[test]
    fn create_local_package() {
        let sender_country = String::from("Canada");
        let recipient_country = sender_country.clone();

        let package = Package::new(sender_country, recipient_country, 1200);

        assert!(!package.is_international());
    }

    #[test]
    fn calculate_transport_fees() {
        let sender_country = String::from("Spain");
        let recipient_country = String::from("Spain");

        let cents_per_gram = 3;

        let package = Package::new(sender_country, recipient_country, 1500);

        assert_eq!(package.get_fees(cents_per_gram), 4500);
        assert_eq!(package.get_fees(cents_per_gram * 2), 9000);
    }
}
