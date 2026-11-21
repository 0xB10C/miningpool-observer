use std::convert::TryFrom;

use serde::Serialize;

const COIN: u64 = 100_000_000;
pub const SIGOP_LIMIT: u64 = 80_000;

pub const THRESHOLD_TRANSACTION_CONSIDERED_LARGE: u64 = 2500; // vByte
pub const THRESHOLD_FEERATE_CONSIDERED_HIGH: f32 = 1000.0; // sat/vByte
pub const THRESHOLD_OUTPUT_CONSIDERED_DUST: u64 = 1000; // sat
pub const THRESHOLD_VALUE_CONSIDERED_HIGH: u64 = 100 * COIN; // sat (100 BTC)
pub const THRESHOLD_TRANSACTION_CONSIDERED_YOUNG: u64 = 90; // seconds
pub const THRESHOLD_SIGOPS_CONSIDERED_MANY: u64 = 1000; // sigops
pub const THRESHOLD_SIGOP_LIMIT_CLOSE: u64 = 70_000; // sigops

type BootstrapColor = &'static str;
// const BLUE: BootstrapColor = "primary";
pub const GRAY: BootstrapColor = "secondary";
pub const YELLOW: BootstrapColor = "warning";
pub const RED: BootstrapColor = "danger";
pub const GREEN: BootstrapColor = "success";
pub const CYAN: BootstrapColor = "info";
pub const BLACK: BootstrapColor = "dark";
pub const WHITE: BootstrapColor = "white";
// const LIGHT: BootstrapColor = "light";

#[derive(Serialize, Eq, PartialEq, Hash, Debug, Clone)]
pub struct Tag {
    pub name: String,
    pub description: Vec<String>,
    pub color: BootstrapColor,
    pub text_color: BootstrapColor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxTag {
    // the value is important for database backwards compatibilty
    // make sure to add new tag to the try_from fn below!

    // important / danger (1000-1999)
    FromSanctioned = 1099,
    ToSanctioned = 1100,
    Conflicting = 1110,

    // warning (2000-2999)
    Large = 2100,
    ZeroFee = 2110,
    HighFeerate = 2120,
    HighValue = 2130,
    ManySigops = 2140,

    // informational (3000-3999)
    // DEPRECATED = 3100, (can be reused)
    Young = 3110,

    // make sure to add new tag to the try_from fn below!

    // secondary (4000-4999)
    Coinbase = 4099,
    Coinjoin = 4100,
    SegWit = 4110,
    Taproot = 4111,
    Multisig = 4120,
    RbfSignaling = 4130,
    OpReturn = 4140,
    CounterParty = 4141,
    RareScriptType = 4142,
    LockByHeight = 4150,
    LockByTimestamp = 4160,
    Consolidation = 4170,
    DustOutput = 4180,
    Inscription = 4190,
}

impl TryFrom<i32> for TxTag {
    type Error = ();

    fn try_from(v: i32) -> Result<Self, Self::Error> {
        match v {
            x if x == TxTag::FromSanctioned as i32 => Ok(TxTag::FromSanctioned),
            x if x == TxTag::ToSanctioned as i32 => Ok(TxTag::ToSanctioned),
            x if x == TxTag::Coinbase as i32 => Ok(TxTag::Coinbase),
            x if x == TxTag::Large as i32 => Ok(TxTag::Large),
            x if x == TxTag::ZeroFee as i32 => Ok(TxTag::ZeroFee),
            x if x == TxTag::HighFeerate as i32 => Ok(TxTag::HighFeerate),
            x if x == TxTag::SegWit as i32 => Ok(TxTag::SegWit),
            x if x == TxTag::Taproot as i32 => Ok(TxTag::Taproot),
            x if x == TxTag::Multisig as i32 => Ok(TxTag::Multisig),
            x if x == TxTag::RbfSignaling as i32 => Ok(TxTag::RbfSignaling),
            x if x == TxTag::OpReturn as i32 => Ok(TxTag::OpReturn),
            x if x == TxTag::CounterParty as i32 => Ok(TxTag::CounterParty),
            x if x == TxTag::RareScriptType as i32 => Ok(TxTag::RareScriptType),
            x if x == TxTag::Coinjoin as i32 => Ok(TxTag::Coinjoin),
            x if x == TxTag::LockByHeight as i32 => Ok(TxTag::LockByHeight),
            x if x == TxTag::LockByTimestamp as i32 => Ok(TxTag::LockByTimestamp),
            x if x == TxTag::Consolidation as i32 => Ok(TxTag::Consolidation),
            x if x == TxTag::DustOutput as i32 => Ok(TxTag::DustOutput),
            x if x == TxTag::HighValue as i32 => Ok(TxTag::HighValue),
            x if x == TxTag::Conflicting as i32 => Ok(TxTag::Conflicting),
            x if x == TxTag::Young as i32 => Ok(TxTag::Young),
            x if x == TxTag::ManySigops as i32 => Ok(TxTag::ManySigops),
            x if x == TxTag::Inscription as i32 => Ok(TxTag::Inscription),
            // FIXME: add new tags here
            _ => Err(()),
        }
    }
}

impl TxTag {
    pub const TX_TAGS: &'static [TxTag; 23] = &[
        // important / danger
        TxTag::FromSanctioned,
        TxTag::ToSanctioned,
        TxTag::Conflicting,
        // warning
        TxTag::Large,
        TxTag::ZeroFee,
        TxTag::HighFeerate,
        TxTag::HighValue,
        TxTag::ManySigops,
        // informational
        TxTag::Young,
        // secondary
        TxTag::Coinbase,
        TxTag::SegWit,
        TxTag::Taproot,
        TxTag::Multisig,
        TxTag::RbfSignaling,
        TxTag::OpReturn,
        TxTag::CounterParty,
        TxTag::RareScriptType,
        TxTag::LockByHeight,
        TxTag::LockByTimestamp,
        TxTag::Coinjoin,
        TxTag::Consolidation,
        TxTag::DustOutput,
        TxTag::Inscription,
    ];

    pub fn value(&self) -> Tag {
        match self {
            TxTag::SegWit => {
                Tag {
                    name: "SegWit spending".to_string(),
                    description: vec!["The transaction has at least one SegWit input.".to_string()],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::Taproot => {
                Tag {
                    name: "Taproot spending".to_string(),
                    description: vec!["The transaction has at least one Taproot input.".to_string()],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::Multisig => {
                Tag {
                    name: "Multisig spending".to_string(),
                    description: vec!["The transaction has at least one input spending a MultiSig script.".to_string()],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::RbfSignaling => {
                Tag {
                    name: "RBF signaling".to_string(),
                    description: vec![
                        "The transaction signals explicit Replace-By-Fee replaceability.".to_string(),
                        "This means the sender can replace the transaction as long as it is unconfirmed.".to_string(),
                        r#"
                        <ul>
                            <li><a target="_blank" rel="noopener" href='https://bitcoinops.org/en/topics/replace-by-fee/'>Bitcoin Optech: Replace-by-fee (RBF)</a></li>
                        </ul>
                        "#.to_string(),
                        ],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::OpReturn => {
                Tag {
                    name: "OP_RETURN".to_string(),
                    description: vec![
                        "The transaction has an OP_RETURN output.".to_string(),
                        "OP_RETURN outputs embed data into the blockchain.".to_string(),
                        ],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::CounterParty => {
                Tag {
                    name: "CounterParty".to_string(),
                    description: vec![
                        "The transaction has at least one CounterParty output.".to_string(),
                        "CounterParty is a protocol building on-top of Bitcoin.".to_string(),
                    ],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::RareScriptType => {
                Tag {
                    name: "Rare Script Type".to_string(),
                    description: vec![
                        "The transaction has one or more Pay-to-Public-Key (P2PK) or Pay-to-Multisig (P2MS) input or output.".to_string(),
                        "These are rarely used nowadays.".to_string(),
                    ],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::LockByHeight => {
                Tag {
                    name: "Height-Locked".to_string(),
                    description: vec!["The transaction is time-locked to only be valid after a certain absolute block height.".to_string()],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::LockByTimestamp => {
                Tag {
                    name: "Timestamp-Locked".to_string(),
                    description: vec!["The transaction is time-locked to only be valid after a certain absolute timestamp.".to_string()],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::Coinbase => {
                Tag {
                    name: "Coinbase".to_string(),
                    description: vec!["The transaction is a coinbase transaction paying the mining pool.".to_string()],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::FromSanctioned => {
                Tag {
                    name: "From Sanctioned".to_string(),
                    description: vec![
                            "The transaction spends an UTXO from a sanctioned address.".to_string(),
                            "Some mining pools adhere to the sanctions and won't include transactions from sanctioned addresses in their blocks.".to_string(),
                        ],
                    color: RED,
                    text_color: WHITE,
                }
            },
            TxTag::ToSanctioned => {
                Tag {
                    name: "To Sanctioned".to_string(),
                    description: vec![
                            "The transaction pays to a sanctioned address.".to_string(),
                            "Some mining pools adhere to the sanctions and won't include transactions to sanctioned addresses in their blocks.".to_string(),
                        ],
                    color: RED,
                    text_color: WHITE,
                }
            },
            TxTag::Coinjoin => {
                Tag {
                    name: "Potential Coinjoin".to_string(),
                    description: vec![
                        "The transaction meets the characteristics of a coinjoin with multiple equal-value outputs.".to_string(),
                        r#"
                            <ul>
                            <li><a target="_blank" rel="noopener" href='https://en.bitcoin.it/Privacy#CoinJoin'>Bitcoin Wiki: Privacy - Coinjoin</a></li>
                            <li><a target="_blank" rel="noopener" href='https://bitcoinops.org/en/topics/coinjoin/'>Bitcoin Optech: Coinjoin</a></li>
                            </ul>
                        "#.to_string(),
                        ],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::Large => {
                Tag {
                    name: "Large".to_string(),
                    description: vec![format!("The transaction is equal to or larger than {} vByte in vsize.", THRESHOLD_TRANSACTION_CONSIDERED_LARGE)],
                    color: YELLOW,
                    text_color: BLACK,
                }
            },
            TxTag::HighFeerate => {
                Tag {
                    name: "High-Feerate".to_string(),
                    description: vec![format!("The transaction has a feerate of {} sat/vByte or higher.", THRESHOLD_FEERATE_CONSIDERED_HIGH)],
                    color: YELLOW,
                    text_color: BLACK,
                }
            },
            TxTag::ZeroFee => {
                Tag {
                    name: "Zero-Fee".to_string(),
                    description: vec![
                        "The transaction does not pay any fees and is not a coinbase transaction.".to_string(),
                        "Zero-fee transactions aren't relayed through the Bitcoin P2P network.".to_string(),
                        "The pool likely <a target=\"_blank\" rel=\"noopener\" href='https://btcinformation.org/en/developer-reference#prioritisetransaction'>prioritized</a> it to add it to the block.".to_string(),
                        ],
                    color: YELLOW,
                    text_color: BLACK,
                }
            },
            TxTag::Consolidation => {
                Tag {
                    name: "Consolidation".to_string(),
                    description: vec![
                        "The transaction meets the characteristics of a consolidation transaction.".to_string(),
                        r#"
                        <ul>
                            <li><a target="_blank" rel="noopener" href='https://en.bitcoin.it/wiki/Techniques_to_reduce_transaction_fees#Consolidation'>Bitcoin Wiki: Techniques to reduce transaction fees - Consolidation</a></li>
                        </ul>
                        "#.to_string(),
                        ],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::DustOutput => {
                Tag {
                    name: "Has Dust Output".to_string(),
                    description: vec![
                        format!("The transaction has at least one output smaller than {} satoshi.", THRESHOLD_OUTPUT_CONSIDERED_DUST),
                        "It's often not economical to spend 'dust outputs' as the fees a spender needs to pay are a large part of the value of the output.".to_string(),
                        "Some miners might choose to filter transactions with (only) dust outputs.".to_string(),
                        "<b>Note:</b> The dust threshold is client-specific and not a network rule.".to_string(),
                        r#"
                        <ul>
                            <li><a target="_blank" rel="noopener" href='https://bitcoin.stackexchange.com/questions/10986/what-is-meant-by-bitcoin-dust'>Bitcoin StackExchange: What is meant by Bitcoin dust?</a></li>
                        </ul>
                        "#.to_string(),
                        ],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
            TxTag::HighValue => {
                Tag {
                    name: "High-Value".to_string(),
                    description: vec![
                            format!("The transaction has a value higher than {} BTC.", THRESHOLD_VALUE_CONSIDERED_HIGH / COIN),
                        ],
                    color: YELLOW,
                    text_color: BLACK,
                }
            },
            TxTag::ManySigops => {
                Tag {
                    name: "Many-Sigops".to_string(),
                    description: vec![
                            format!("The transaction has more than {} sigops (signature operations).", THRESHOLD_SIGOPS_CONSIDERED_MANY),
                        ],
                    color: YELLOW,
                    text_color: BLACK,
                }
            },
            TxTag::Conflicting => {
                Tag {
                    name: "Conflicting".to_string(),
                    description: vec![
                            "The transaction conflicts with a transaction from the other set.".to_string(),
                            "If this transaction is in a template, then it conflicts with a transaction in the block.".to_string(),
                            "If this transaction is in a block, then it conflicts with a transaction in the template.".to_string(),
                            "A conflicting transaction <i>could</i> indicate an attempted zero-confirmation double-spend attack.".to_string(),
                            "For example, a malicious party could have sent two conflicting transactions to a merchant and a mining pool.".to_string(),
                            "<b>Note:</b> This should not be confused with a protocol-level double-spend where conflicting transactions are accepted into the chain".to_string(),
                        ],
                    color: RED,
                    text_color: WHITE,
                }
            },
            TxTag::Young => {
                Tag {
                    name: "Young".to_string(),
                    description: vec![
                            format!("The transaction hasn't been in the mempool for longer than {} seconds.", THRESHOLD_TRANSACTION_CONSIDERED_YOUNG),
                            "If this transaction wasn't included in a block, it could be that the transaction hadn't propagated to the pool when the block was constructed.".to_string(),
                        ],
                    color: CYAN,
                    text_color: WHITE,
                }
            },
            TxTag::Inscription => {
                Tag {
                    name: "Inscription".to_string(),
                    description: vec![
                            format!("The transaction has at least one input revealing an Ordinals inscription."),
                        ],
                    color: GRAY,
                    text_color: WHITE,
                }
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockTag {
    // the value is important for database backwards compatibilty
    // make sure to add new tag to the try_from fn below!

    // important / danger (1000-1999)
    // StartHere = 1100,

    // warning (2000-2999)
    SigopsLimitClose = 2100,

    // informational (3000-3999)
    TaprootSignaling = 3100,
    // secondary (4000-4999)
    // StartHere = 4100,
}

impl TryFrom<i32> for BlockTag {
    type Error = ();

    fn try_from(v: i32) -> Result<Self, Self::Error> {
        match v {
            x if x == BlockTag::TaprootSignaling as i32 => Ok(BlockTag::TaprootSignaling),
            x if x == BlockTag::SigopsLimitClose as i32 => Ok(BlockTag::SigopsLimitClose),
            // FIXME: add new tags here
            _ => Err(()),
        }
    }
}

impl BlockTag {
    pub const BLOCK_TAGS: &'static [BlockTag; 2] = &[
        // important / danger
        //
        // warning
        BlockTag::SigopsLimitClose,
        //
        // informational
        BlockTag::TaprootSignaling,
        // secondary
        //
    ];

    pub fn value(&self) -> Tag {
        match self {
            BlockTag::SigopsLimitClose => Tag {
                name: "Close to Sigop Limit".to_string(),
                description: vec![format!(
                    "The block is close (> {} sigops) to the sigop limit of {}.",
                    THRESHOLD_SIGOP_LIMIT_CLOSE, SIGOP_LIMIT
                )
                .to_string()],
                color: YELLOW,
                text_color: BLACK,
            },
            BlockTag::TaprootSignaling => Tag {
                name: "Taproot Signaling".to_string(),
                description: vec!["The block signals for Taproot.".to_string()],
                color: CYAN,
                text_color: WHITE,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// The severity of a tag is encoded in its id. This maps the id range to
    /// the color the tag is expected to be displayed in.
    fn expected_color_for_id(id: i32) -> BootstrapColor {
        match id {
            1000..=1999 => RED,
            2000..=2999 => YELLOW,
            3000..=3999 => CYAN,
            4000..=4999 => GRAY,
            _ => panic!("tag id {} is not in a known severity range", id),
        }
    }

    #[test]
    fn tx_tags_round_trip_through_i32() {
        for tag in TxTag::TX_TAGS.iter() {
            let id = *tag as i32;
            assert_eq!(
                TxTag::try_from(id),
                Ok(*tag),
                "the TxTag {:?} with id {} is missing from the TryFrom<i32> impl",
                tag,
                id
            );
        }
    }

    #[test]
    fn block_tags_round_trip_through_i32() {
        for tag in BlockTag::BLOCK_TAGS.iter() {
            let id = *tag as i32;
            assert_eq!(
                BlockTag::try_from(id),
                Ok(*tag),
                "the BlockTag {:?} with id {} is missing from the TryFrom<i32> impl",
                tag,
                id
            );
        }
    }

    #[test]
    fn every_tx_tag_is_in_the_tag_list() {
        // All tag ids are between 1000 and 4999.
        for id in 0..=9999 {
            if let Ok(tag) = TxTag::try_from(id) {
                assert!(
                    TxTag::TX_TAGS.contains(&tag),
                    "the TxTag {:?} with id {} is missing from TX_TAGS",
                    tag,
                    id
                );
            }
        }
    }

    #[test]
    fn every_block_tag_is_in_the_tag_list() {
        // All tag ids are between 1000 and 4999.
        for id in 0..=9999 {
            if let Ok(tag) = BlockTag::try_from(id) {
                assert!(
                    BlockTag::BLOCK_TAGS.contains(&tag),
                    "the BlockTag {:?} with id {} is missing from BLOCK_TAGS",
                    tag,
                    id
                );
            }
        }
    }

    #[test]
    fn tx_tag_list_has_no_duplicates() {
        let mut seen: HashSet<i32> = HashSet::new();
        for tag in TxTag::TX_TAGS.iter() {
            assert!(
                seen.insert(*tag as i32),
                "the TxTag {:?} is listed twice in TX_TAGS",
                tag
            );
        }
    }

    #[test]
    fn block_tag_list_has_no_duplicates() {
        let mut seen: HashSet<i32> = HashSet::new();
        for tag in BlockTag::BLOCK_TAGS.iter() {
            assert!(
                seen.insert(*tag as i32),
                "the BlockTag {:?} is listed twice in BLOCK_TAGS",
                tag
            );
        }
    }

    #[test]
    fn unknown_tx_tag_ids_are_rejected() {
        // 3100 is a deprecated tag id that can be reused. Until it is reused,
        // it must not be converted into a tag.
        for id in [0, -1, 1, 3100, 2101, 4999, 9999, i32::MIN, i32::MAX] {
            assert_eq!(
                TxTag::try_from(id),
                Err(()),
                "the unknown tag id {} should not convert into a TxTag",
                id
            );
        }
    }

    #[test]
    fn unknown_block_tag_ids_are_rejected() {
        for id in [0, -1, 1, 2101, 4100, 9999, i32::MIN, i32::MAX] {
            assert_eq!(
                BlockTag::try_from(id),
                Err(()),
                "the unknown tag id {} should not convert into a BlockTag",
                id
            );
        }
    }

    #[test]
    fn tx_tag_colors_match_their_severity_range() {
        for tag in TxTag::TX_TAGS.iter() {
            let id = *tag as i32;
            assert_eq!(
                tag.value().color,
                expected_color_for_id(id),
                "the color of the TxTag {:?} does not match its severity range",
                tag
            );
        }
    }

    #[test]
    fn block_tag_colors_match_their_severity_range() {
        for tag in BlockTag::BLOCK_TAGS.iter() {
            let id = *tag as i32;
            assert_eq!(
                tag.value().color,
                expected_color_for_id(id),
                "the color of the BlockTag {:?} does not match its severity range",
                tag
            );
        }
    }

    #[test]
    fn warning_tags_use_black_text() {
        for tag in TxTag::TX_TAGS.iter() {
            if (*tag as i32) / 1000 == 2 {
                assert_eq!(tag.value().text_color, BLACK, "TxTag {:?}", tag);
            }
        }
        for tag in BlockTag::BLOCK_TAGS.iter() {
            if (*tag as i32) / 1000 == 2 {
                assert_eq!(tag.value().text_color, BLACK, "BlockTag {:?}", tag);
            }
        }
    }

    #[test]
    fn tx_tag_values_have_a_name_and_a_description() {
        for tag in TxTag::TX_TAGS.iter() {
            let value = tag.value();
            assert!(!value.name.is_empty(), "TxTag {:?} has an empty name", tag);
            assert!(
                !value.description.is_empty(),
                "TxTag {:?} has no description",
                tag
            );
            for line in value.description.iter() {
                assert!(
                    !line.trim().is_empty(),
                    "TxTag {:?} has an empty description line",
                    tag
                );
            }
        }
    }

    #[test]
    fn block_tag_values_have_a_name_and_a_description() {
        for tag in BlockTag::BLOCK_TAGS.iter() {
            let value = tag.value();
            assert!(
                !value.name.is_empty(),
                "BlockTag {:?} has an empty name",
                tag
            );
            assert!(
                !value.description.is_empty(),
                "BlockTag {:?} has no description",
                tag
            );
            for line in value.description.iter() {
                assert!(
                    !line.trim().is_empty(),
                    "BlockTag {:?} has an empty description line",
                    tag
                );
            }
        }
    }

    #[test]
    fn tx_tag_names_are_unique() {
        let mut seen: HashSet<String> = HashSet::new();
        for tag in TxTag::TX_TAGS.iter() {
            let name = tag.value().name;
            assert!(
                seen.insert(name.clone()),
                "the tag name '{}' is used twice",
                name
            );
        }
    }

    #[test]
    fn block_tag_names_are_unique() {
        let mut seen: HashSet<String> = HashSet::new();
        for tag in BlockTag::BLOCK_TAGS.iter() {
            let name = tag.value().name;
            assert!(
                seen.insert(name.clone()),
                "the tag name '{}' is used twice",
                name
            );
        }
    }

    #[test]
    fn thresholds_have_the_expected_values() {
        // The thresholds end up in the tag descriptions and decide which
        // transactions and blocks are tagged, so changing one is a visible
        // change.
        assert_eq!(COIN, 100_000_000);
        assert_eq!(SIGOP_LIMIT, 80_000);
        assert_eq!(THRESHOLD_TRANSACTION_CONSIDERED_LARGE, 2_500);
        assert_eq!(THRESHOLD_FEERATE_CONSIDERED_HIGH, 1_000.0);
        assert_eq!(THRESHOLD_OUTPUT_CONSIDERED_DUST, 1_000);
        assert_eq!(THRESHOLD_VALUE_CONSIDERED_HIGH, 10_000_000_000);
        assert_eq!(THRESHOLD_TRANSACTION_CONSIDERED_YOUNG, 90);
        assert_eq!(THRESHOLD_SIGOPS_CONSIDERED_MANY, 1_000);
        assert_eq!(THRESHOLD_SIGOP_LIMIT_CLOSE, 70_000);
        // 100 BTC
        assert!(TxTag::HighValue.value().description[0].contains(" 100 BTC"));
    }

    #[test]
    fn tag_descriptions_mention_their_thresholds() {
        assert!(TxTag::Large.value().description[0]
            .contains(&THRESHOLD_TRANSACTION_CONSIDERED_LARGE.to_string()));
        assert!(TxTag::HighFeerate.value().description[0]
            .contains(&THRESHOLD_FEERATE_CONSIDERED_HIGH.to_string()));
        assert!(TxTag::HighValue.value().description[0]
            .contains(&(THRESHOLD_VALUE_CONSIDERED_HIGH / COIN).to_string()));
        assert!(TxTag::ManySigops.value().description[0]
            .contains(&THRESHOLD_SIGOPS_CONSIDERED_MANY.to_string()));
        assert!(TxTag::DustOutput.value().description[0]
            .contains(&THRESHOLD_OUTPUT_CONSIDERED_DUST.to_string()));
        assert!(TxTag::Young.value().description[0]
            .contains(&THRESHOLD_TRANSACTION_CONSIDERED_YOUNG.to_string()));
        let sigops_limit_close = BlockTag::SigopsLimitClose.value();
        assert!(
            sigops_limit_close.description[0].contains(&THRESHOLD_SIGOP_LIMIT_CLOSE.to_string())
        );
        assert!(sigops_limit_close.description[0].contains(&SIGOP_LIMIT.to_string()));
    }
}
