//! 상점: 꾸미기 아이템과 집 업그레이드. 재화는 현금 결제가 없는 로컬 게임 내 재화다.
//! 가격은 조정 가능한 초기값.

use crate::pet::{Pet, Tuning};

/// 착용 부위. 부위마다 하나씩만 착용한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Slot {
    Hat,
    Glasses,
    Neck,
    Clothes,
    Shoes,
}

impl Slot {
    pub const ALL: [Slot; 5] = [Slot::Hat, Slot::Glasses, Slot::Neck, Slot::Clothes, Slot::Shoes];

    pub fn name(self) -> &'static str {
        match self {
            Slot::Hat => "모자",
            Slot::Glasses => "얼굴 장식",
            Slot::Neck => "목 장식",
            Slot::Clothes => "옷",
            Slot::Shoes => "신발",
        }
    }

    /// 저장용 키.
    pub fn key(self) -> &'static str {
        match self {
            Slot::Hat => "hat",
            Slot::Glasses => "glasses",
            Slot::Neck => "neck",
            Slot::Clothes => "clothes",
            Slot::Shoes => "shoes",
        }
    }

    pub fn from_key(key: &str) -> Option<Slot> {
        Slot::ALL.into_iter().find(|s| s.key() == key)
    }
}

pub struct ItemDef {
    pub id: &'static str,
    pub name: &'static str,
    pub price: i64,
    pub slot: Slot,
}

const fn def(id: &'static str, name: &'static str, price: i64, slot: Slot) -> ItemDef {
    ItemDef { id, name, price, slot }
}

pub const ITEMS: [ItemDef; 104] = [
    def("party", "파티 고깔", 60, Slot::Hat),
    def("beanie", "빨간 비니", 150, Slot::Hat),
    def("straw", "밀짚모자", 200, Slot::Hat),
    def("crown", "왕관", 500, Slot::Hat),
    def("headbow", "머리 리본", 90, Slot::Hat),
    def("flower_crown", "화관", 130, Slot::Hat),
    def("cap", "야구 모자", 170, Slot::Hat),
    def("chef", "요리사 모자", 220, Slot::Hat),
    def("santa", "산타 모자", 260, Slot::Hat),
    def("chick", "병아리", 320, Slot::Hat),
    def("wizard", "마법사 모자", 400, Slot::Hat),
    def("flower", "꽃 한 송이", 100, Slot::Hat),
    def("beret", "베레모", 160, Slot::Hat),
    def("bunny_ears", "토끼 귀", 200, Slot::Hat),
    def("cowboy", "카우보이 모자", 240, Slot::Hat),
    def("mortarboard", "학사모", 280, Slot::Hat),
    def("pirate", "해적 모자", 300, Slot::Hat),
    def("tophat", "실크햇", 360, Slot::Hat),
    def("round_glasses", "동글 안경", 120, Slot::Glasses),
    def("sunglasses", "선글라스", 180, Slot::Glasses),
    def("heart_glasses", "하트 안경", 250, Slot::Glasses),
    def("movie_glasses", "3D 안경", 150, Slot::Glasses),
    def("goggles", "고글", 220, Slot::Glasses),
    def("star_glasses", "별 안경", 280, Slot::Glasses),
    def("blush", "볼터치", 90, Slot::Glasses),
    def("mask", "마스크", 120, Slot::Glasses),
    def("mustache", "콧수염", 160, Slot::Glasses),
    def("eyepatch", "해적 안대", 200, Slot::Glasses),
    def("ribbon", "리본", 80, Slot::Neck),
    def("scarf", "목도리", 140, Slot::Neck),
    def("bowtie", "나비넥타이", 160, Slot::Neck),
    def("bell", "방울 목걸이", 110, Slot::Neck),
    def("bandana", "반다나", 130, Slot::Neck),
    def("necktie", "넥타이", 190, Slot::Neck),
    def("pearls", "진주 목걸이", 280, Slot::Neck),
    def("medal", "금메달", 350, Slot::Neck),
    def("lei", "꽃목걸이", 170, Slot::Neck),
    def("bib", "턱받이", 200, Slot::Neck),
    def("sailor", "세일러 카라", 260, Slot::Neck),
    def("capelet", "임금님 망토", 380, Slot::Neck),
    def("green_scarf", "초록 목도리", 140, Slot::Neck),
    def("blue_scarf", "파란 목도리", 140, Slot::Neck),
    def("nametag", "이름표", 180, Slot::Neck),
    def("heart_necklace", "하트 목걸이", 240, Slot::Neck),
    def("brown_wear", "갈색 옷", 200, Slot::Clothes),
    def("red_wear", "빨간 옷", 300, Slot::Clothes),
    def("blue_wear", "파란 옷", 300, Slot::Clothes),
    def("green_wear", "초록 옷", 300, Slot::Clothes),
    def("blue_knit", "파란 니트", 400, Slot::Clothes),
    def("red_knit", "빨간 니트", 400, Slot::Clothes),
    def("yellow_knit", "노란 니트", 400, Slot::Clothes),
    def("pink_knit", "분홍 니트", 400, Slot::Clothes),
    def("green_knit", "초록 니트", 400, Slot::Clothes),
    def("coral_hoodie", "코랄 후드티", 500, Slot::Clothes),
    def("sky_hoodie", "하늘색 후드티", 500, Slot::Clothes),
    def("yellow_hoodie", "노란 후드티", 500, Slot::Clothes),
    def("mint_hoodie", "민트 후드티", 500, Slot::Clothes),
    def("purple_hoodie", "보라 후드티", 500, Slot::Clothes),
    def("teal_hanbok", "청록 한복", 700, Slot::Clothes),
    def("pink_hanbok", "분홍 한복", 700, Slot::Clothes),
    def("yellow_hanbok", "노랑 한복", 700, Slot::Clothes),
    def("pink_bunny", "토끼 올인원", 600, Slot::Clothes),
    def("yellow_bear", "곰돌이 집업", 600, Slot::Clothes),
    def("green_dino", "초록 공룡", 650, Slot::Clothes),
    def("yellow_dino", "노랑 공룡", 650, Slot::Clothes),
    def("white_dino", "하양 공룡", 650, Slot::Clothes),
    def("pink_dino", "분홍 공룡", 650, Slot::Clothes),
    def("red_dino", "빨강 공룡", 650, Slot::Clothes),
    def("camel_trench", "카멜 트렌치", 800, Slot::Clothes),
    def("red_trench", "빨강 트렌치", 800, Slot::Clothes),
    def("pink_trench", "분홍 트렌치", 800, Slot::Clothes),
    def("sky_trench", "하늘 트렌치", 800, Slot::Clothes),
    def("olive_trench", "올리브 트렌치", 800, Slot::Clothes),
    def("lavender_cape", "보라 곰 망토", 700, Slot::Clothes),
    def("pink_cape", "분홍 곰 망토", 700, Slot::Clothes),
    def("sky_cape", "하늘 곰 망토", 700, Slot::Clothes),
    def("yellow_cape", "노랑 곰 망토", 700, Slot::Clothes),
    def("mint_cape", "민트 곰 망토", 700, Slot::Clothes),
    def("sky_puffer", "하늘 곰 패딩", 750, Slot::Clothes),
    def("pink_puffer", "분홍 곰 패딩", 750, Slot::Clothes),
    def("yellow_puffer", "노랑 곰 패딩", 750, Slot::Clothes),
    def("red_puffer", "빨강 곰 패딩", 750, Slot::Clothes),
    def("purple_puffer", "보라 곰 패딩", 750, Slot::Clothes),
    def("santa_coat", "산타 코트", 800, Slot::Clothes),
    def("bear_fleece", "곰돌이 보아 집업", 800, Slot::Clothes),
    def("red_boots", "빨간 장화", 180, Slot::Shoes),
    def("yellow_boots", "노란 장화", 180, Slot::Shoes),
    def("blue_boots", "파란 장화", 180, Slot::Shoes),
    def("pink_boots", "분홍 장화", 200, Slot::Shoes),
    def("purple_boots", "보라 장화", 200, Slot::Shoes),
    def("red_sneakers", "빨강 스니커즈", 260, Slot::Shoes),
    def("blue_sneakers", "파랑 스니커즈", 260, Slot::Shoes),
    def("yellow_sneakers", "노랑 스니커즈", 260, Slot::Shoes),
    def("pink_sneakers", "분홍 스니커즈", 260, Slot::Shoes),
    def("mint_sneakers", "민트 스니커즈", 260, Slot::Shoes),
    def("brown_sandals", "갈색 샌들", 220, Slot::Shoes),
    def("red_sandals", "빨강 샌들", 220, Slot::Shoes),
    def("blue_sandals", "파랑 샌들", 220, Slot::Shoes),
    def("pink_sandals", "분홍 샌들", 220, Slot::Shoes),
    def("black_oxfords", "검정 구두", 300, Slot::Shoes),
    def("brown_oxfords", "갈색 구두", 300, Slot::Shoes),
    def("wine_oxfords", "와인 구두", 300, Slot::Shoes),
    def("white_oxfords", "흰 구두", 320, Slot::Shoes),
    def("red_oxfords", "빨강 구두", 320, Slot::Shoes),
];

/// 집 단계 이름. 0은 집 없음.
pub const HOUSE_NAMES: [&str; 4] = ["없음", "방석", "나무 집", "파란 지붕 집"];
/// `HOUSE_PRICES[n]`은 n단계에서 n+1단계로 올리는 가격.
pub const HOUSE_PRICES: [i64; 3] = [500, 1500, 4000];
pub const MAX_HOUSE_LEVEL: u32 = HOUSE_PRICES.len() as u32;

pub fn item(id: &str) -> Option<&'static ItemDef> {
    ITEMS.iter().find(|i| i.id == id)
}

/// 간식. 고르면 값을 치르고 바로 먹인다(쌓아 두지 않는다).
pub struct SnackDef {
    pub id: &'static str,
    pub name: &'static str,
    /// 기본 간식 가격(`Tuning::snack_price`)의 몇 배인지.
    pub price_x: i64,
    pub satiety: f64,
    pub mood: f64,
    pub affinity: u64,
}

impl SnackDef {
    pub fn price(&self, t: &Tuning) -> i64 {
        t.snack_price * self.price_x
    }
}

const fn treat(id: &'static str, name: &'static str, price_x: i64, satiety: f64, mood: f64, affinity: u64) -> SnackDef {
    SnackDef { id, name, price_x, satiety, mood, affinity }
}

/// 첫 번째가 기본 간식이다. 비쌀수록 더 많이 오르지만 재화당 효율은 낮아진다.
pub const SNACKS: [SnackDef; 9] = [
    treat("gum", "개껌", 1, 10.0, 15.0, 2),
    treat("carrot", "당근", 2, 18.0, 12.0, 2),
    treat("sweet_potato", "고구마", 3, 28.0, 16.0, 3),
    treat("jerky", "육포", 4, 15.0, 30.0, 4),
    treat("cheese", "치즈", 5, 12.0, 38.0, 5),
    treat("bone", "고기 뼈다귀", 6, 20.0, 40.0, 6),
    treat("drumstick", "닭다리", 8, 40.0, 35.0, 7),
    treat("puppuccino", "멍푸치노", 10, 15.0, 60.0, 8),
    treat("cake", "생일 케이크", 16, 45.0, 70.0, 12),
];

pub fn snack(id: &str) -> Option<&'static SnackDef> {
    SNACKS.iter().find(|s| s.id == id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purchase {
    Bought,
    AlreadyOwned,
    NotEnoughCoins,
    UnknownItem,
    MaxLevel,
}

impl Pet {
    /// 재화 차감과 보관함 추가를 한 번에 한다. 이미 가진 아이템은 다시 사지지 않는다.
    pub fn buy(&mut self, id: &str) -> Purchase {
        let Some(def) = item(id) else { return Purchase::UnknownItem };
        if self.owned.contains(def.id) {
            return Purchase::AlreadyOwned;
        }
        if self.coins < def.price {
            return Purchase::NotEnoughCoins;
        }
        self.coins -= def.price;
        self.owned.insert(def.id.to_string());
        Purchase::Bought
    }

    /// 가진 아이템만 착용할 수 있다. 같은 부위의 기존 아이템은 자동으로 벗는다.
    pub fn wear(&mut self, id: &str) -> bool {
        match item(id) {
            Some(def) if self.owned.contains(def.id) => {
                self.worn.insert(def.slot, def.id.to_string());
                true
            }
            _ => false,
        }
    }

    pub fn take_off(&mut self, slot: Slot) {
        self.worn.remove(&slot);
    }

    pub fn wearing(&self, slot: Slot) -> Option<&str> {
        self.worn.get(&slot).map(String::as_str)
    }

    pub fn next_house_price(&self) -> Option<i64> {
        HOUSE_PRICES.get(self.house_level as usize).copied()
    }

    pub fn upgrade_house(&mut self) -> Purchase {
        let Some(price) = self.next_house_price() else { return Purchase::MaxLevel };
        if self.coins < price {
            return Purchase::NotEnoughCoins;
        }
        self.coins -= price;
        self.house_level += 1;
        Purchase::Bought
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_ids_are_unique_and_slot_keys_round_trip() {
        for (i, a) in ITEMS.iter().enumerate() {
            assert!(ITEMS.iter().skip(i + 1).all(|b| b.id != a.id));
        }
        for slot in Slot::ALL {
            assert_eq!(Slot::from_key(slot.key()), Some(slot));
        }
    }

    #[test]
    fn buying_twice_charges_once() {
        let mut p = Pet::new(0);
        p.coins = 1000;
        assert_eq!(p.buy("beanie"), Purchase::Bought);
        assert_eq!(p.buy("beanie"), Purchase::AlreadyOwned);
        assert_eq!(p.coins, 850);
        assert_eq!(p.buy("nope"), Purchase::UnknownItem);
    }

    #[test]
    fn cannot_buy_without_coins_or_wear_unowned() {
        let mut p = Pet::new(0);
        p.coins = 59;
        assert_eq!(p.buy("party"), Purchase::NotEnoughCoins);
        assert_eq!(p.coins, 59);
        assert!(!p.wear("party"));
        p.coins = 60;
        assert_eq!(p.buy("party"), Purchase::Bought);
        assert!(p.wear("party"));
        assert_eq!(p.wearing(Slot::Hat), Some("party"));
        p.take_off(Slot::Hat);
        assert_eq!(p.wearing(Slot::Hat), None);
    }

    #[test]
    fn one_item_per_slot_and_slots_are_independent() {
        let mut p = Pet::new(0);
        p.coins = 10_000;
        for id in ["party", "crown", "sunglasses", "scarf"] {
            assert_eq!(p.buy(id), Purchase::Bought);
            assert!(p.wear(id));
        }
        assert_eq!(p.wearing(Slot::Hat), Some("crown"));
        assert_eq!(p.wearing(Slot::Glasses), Some("sunglasses"));
        assert_eq!(p.wearing(Slot::Neck), Some("scarf"));
        assert_eq!(p.wearing(Slot::Shoes), None);
    }

    #[test]
    fn house_upgrades_in_order_until_max() {
        let mut p = Pet::new(0);
        p.coins = 499;
        assert_eq!(p.upgrade_house(), Purchase::NotEnoughCoins);
        p.coins = 500 + 1500 + 4000;
        for level in 1..=MAX_HOUSE_LEVEL {
            assert_eq!(p.upgrade_house(), Purchase::Bought);
            assert_eq!(p.house_level, level);
        }
        assert_eq!(p.coins, 0);
        assert_eq!(p.upgrade_house(), Purchase::MaxLevel);
    }
}
