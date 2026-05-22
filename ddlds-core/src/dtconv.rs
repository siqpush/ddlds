use sqlparser::ast::{ArrayElemTypeDef, DataType, StructField};
use std::fmt::{self, Display, Formatter};

/// Every Rust type [`conv`] is able to produce from a SQL [`DataType`].
///
/// Modelling the result as an enum (rather than a bare `String`) means the
/// compiler verifies that each match arm yields a real, correctly-spelled
/// type, and keeps all of the textual formatting in the [`Display`] impl.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RustType {
    // Signed integers
    I8,
    I16,
    I32,
    I64,
    I128,
    // Unsigned integers
    U8,
    U16,
    U32,
    U64,
    U128,
    // Floating point
    F32,
    F64,
    // Other primitives
    Bool,
    Char,
    Str,
    // Library leaf types
    Uuid,
    Any,
    NaiveDate,
    NaiveTime,
    NaiveDateTime,
    Duration,
    JsonValue,
    /// A type referred to by name (custom / user-defined or a named table).
    Named(String),
    // Composite / recursive types
    Vec(Box<RustType>),
    Array(Box<RustType>, u64),
    Map(Box<RustType>, Box<RustType>),
    Set(Box<RustType>),
    Tuple(Vec<RustType>),
    Option(Box<RustType>),
}

impl Display for RustType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            RustType::I8 => f.write_str("i8"),
            RustType::I16 => f.write_str("i16"),
            RustType::I32 => f.write_str("i32"),
            RustType::I64 => f.write_str("i64"),
            RustType::I128 => f.write_str("i128"),
            RustType::U8 => f.write_str("u8"),
            RustType::U16 => f.write_str("u16"),
            RustType::U32 => f.write_str("u32"),
            RustType::U64 => f.write_str("u64"),
            RustType::U128 => f.write_str("u128"),
            RustType::F32 => f.write_str("f32"),
            RustType::F64 => f.write_str("f64"),
            RustType::Bool => f.write_str("bool"),
            RustType::Char => f.write_str("char"),
            RustType::Str => f.write_str("String"),
            RustType::Uuid => f.write_str("Uuid"),
            RustType::Any => f.write_str("Box<dyn Any>"),
            RustType::NaiveDate => f.write_str("chrono::NaiveDate"),
            RustType::NaiveTime => f.write_str("chrono::NaiveTime"),
            RustType::NaiveDateTime => f.write_str("chrono::NaiveDateTime"),
            RustType::Duration => f.write_str("chrono::Duration"),
            RustType::JsonValue => f.write_str("serde_json::Value"),
            RustType::Named(name) => f.write_str(name),
            RustType::Vec(inner) => write!(f, "Vec<{inner}>"),
            RustType::Array(inner, size) => write!(f, "[{inner}; {size}]"),
            RustType::Map(key, value) => write!(f, "HashMap<{key}, {value}>"),
            RustType::Set(inner) => write!(f, "HashSet<{inner}>"),
            RustType::Tuple(elems) => {
                f.write_str("(")?;
                for (i, elem) in elems.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{elem}")?;
                }
                f.write_str(")")
            }
            RustType::Option(inner) => write!(f, "Option<{inner}>"),
        }
    }
}

pub fn conv(dt: &DataType) -> RustType {
    match dt {
        DataType::Int(_) => RustType::I32,
        DataType::Varchar(_) => RustType::Str,
        DataType::Decimal(_) => RustType::F64,
        DataType::Bit(_) => RustType::U8,
        DataType::Text => RustType::Str,
        DataType::Date => RustType::NaiveDate,
        DataType::AnyType => RustType::Any,
        DataType::NamedTable { name, columns: _ } => RustType::Named(name.to_string()),
        DataType::Character(_) => RustType::Char,
        DataType::Char(_) => RustType::Char,
        DataType::CharacterVarying(_) => RustType::Char,
        DataType::CharVarying(_) => RustType::Char,
        DataType::Nvarchar(_) => RustType::Str,
        DataType::Uuid => RustType::Uuid,
        DataType::Binary(_) => RustType::Vec(Box::new(RustType::U8)),
        DataType::Varbinary(_) => RustType::Vec(Box::new(RustType::U8)),
        DataType::Bytes(b) => match b {
            Some(b) => RustType::Array(Box::new(RustType::U8), *b),
            None => RustType::Vec(Box::new(RustType::U8)),
        },
        DataType::Numeric(_) => RustType::F64,
        DataType::DecimalUnsigned(_) => RustType::F64,
        DataType::BigNumeric(_) => RustType::I128,
        DataType::BigDecimal(_) => RustType::F64,
        DataType::Dec(_) => RustType::F64,
        DataType::DecUnsigned(_) => RustType::F64,
        DataType::Float(_) => RustType::F32,
        DataType::FloatUnsigned(_) => RustType::F32,
        DataType::TinyInt(_) => RustType::I8,
        DataType::TinyIntUnsigned(_) => RustType::U8,
        DataType::UTinyInt => RustType::U8,
        DataType::Int2(_) => RustType::I16,
        DataType::Int2Unsigned(_) => RustType::U16,
        DataType::SmallInt(_) => RustType::I16,
        DataType::SmallIntUnsigned(_) => RustType::U16,
        DataType::USmallInt => RustType::U16,
        DataType::MediumInt(_) => RustType::I32,
        DataType::MediumIntUnsigned(_) => RustType::U32,
        DataType::Int4(_) => RustType::I32,
        DataType::Int8(_) => RustType::I64,
        DataType::Int16 => RustType::I128,
        DataType::Int32 => RustType::I32,
        DataType::Int64 => RustType::I64,
        DataType::Int128 => RustType::I128,
        DataType::Int256 => RustType::I128,
        DataType::Integer(_) => RustType::I32,
        DataType::IntUnsigned(_) => RustType::U32,
        DataType::Int4Unsigned(_) => RustType::U32,
        DataType::IntegerUnsigned(_) => RustType::U32,
        DataType::HugeInt => RustType::I128,
        DataType::UHugeInt => RustType::U128,
        DataType::UInt8 => RustType::U8,
        DataType::UInt16 => RustType::U16,
        DataType::UInt32 => RustType::U32,
        DataType::UInt64 => RustType::U64,
        DataType::UInt128 => RustType::U128,
        DataType::UInt256 => RustType::U128,
        DataType::BigInt(_) => RustType::I128,
        DataType::BigIntUnsigned(_) => RustType::U128,
        DataType::UBigInt => RustType::U128,
        DataType::Int8Unsigned(_) => RustType::U8,
        DataType::Signed => RustType::I32,
        DataType::SignedInteger => RustType::I32,
        DataType::Unsigned => RustType::U32,
        DataType::UnsignedInteger => RustType::U32,
        DataType::Float4 => RustType::F32,
        DataType::Float32 => RustType::F32,
        DataType::Float64 => RustType::F64,
        DataType::Float8 => RustType::F64,
        DataType::Double(_) => RustType::F64,
        DataType::DoubleUnsigned(_) => RustType::F64,
        DataType::DoublePrecision => RustType::F64,
        DataType::DoublePrecisionUnsigned => RustType::U64,
        DataType::Real => RustType::F64,
        DataType::RealUnsigned => RustType::F64,
        DataType::Bool => RustType::Bool,
        DataType::Boolean => RustType::Bool,
        DataType::Date32 => RustType::I32,
        DataType::Time(_, _) => RustType::NaiveTime,
        DataType::Datetime(_) => RustType::NaiveDateTime,
        DataType::Datetime64(_, _) => RustType::NaiveDateTime,
        DataType::Timestamp(_, _) => RustType::NaiveDateTime,
        DataType::TimestampNtz(_) => RustType::NaiveDateTime,
        DataType::Interval { .. } => RustType::Duration,
        DataType::JSON => RustType::JsonValue,
        DataType::JSONB => RustType::JsonValue,
        DataType::Regclass => RustType::Str,
        DataType::TinyText => RustType::Str,
        DataType::MediumText => RustType::Str,
        DataType::LongText => RustType::Str,
        DataType::String(_) => RustType::Str,
        DataType::FixedString(_) => RustType::Str,
        DataType::Bytea => RustType::Vec(Box::new(RustType::U8)),
        DataType::BitVarying(_) => RustType::U8,
        DataType::VarBit(_) => RustType::U8,
        DataType::Custom(n, _) => RustType::Named(n.to_string()),
        DataType::Array(array_type) => match array_type {
            ArrayElemTypeDef::AngleBracket(v) => RustType::Vec(Box::new(conv(v))),
            ArrayElemTypeDef::SquareBracket(v, Some(size)) => {
                RustType::Array(Box::new(conv(v)), *size)
            }
            ArrayElemTypeDef::SquareBracket(v, None) => RustType::Vec(Box::new(conv(v))),
            ArrayElemTypeDef::Parenthesis(v) => RustType::Vec(Box::new(conv(v))),
            ArrayElemTypeDef::None => unimplemented!("adding Generics not yet implemented"),
        },
        DataType::Map(k, v) => RustType::Map(Box::new(conv(k)), Box::new(conv(v))),
        DataType::Tuple(a) => RustType::Tuple(
            a.iter()
                .map(|arg0: &StructField| conv(&arg0.field_type))
                .collect(),
        ),
        DataType::Set(_v) => RustType::Set(Box::new(RustType::Str)),
        DataType::Nullable(v) => RustType::Option(Box::new(conv(v.as_ref()))),
        DataType::LowCardinality(v) => conv(v.as_ref()),
        DataType::Table(_v) => unimplemented!("Table conversion not yet implemented"),
        DataType::Unspecified => {
            unimplemented!("Unspecified type conversion not yet implemented")
        }
        DataType::Trigger => {
            unimplemented!("Trigger type conversion not yet implemented")
        }
        DataType::GeometricType(_v) => {
            unimplemented!("Geometric type conversion not yet implemented")
        }
        DataType::TsVector => {
            unimplemented!("TsVector type conversion not yet implemented")
        }
        DataType::TsQuery => {
            unimplemented!("TsQuery type conversion not yet implemented")
        }
        DataType::CharacterLargeObject(_) => {
            unimplemented!("CharacterLargeObject conversion not yet implemented")
        }
        DataType::CharLargeObject(_) => {
            unimplemented!("CharLargeObject conversion not yet implemented")
        }
        DataType::Clob(_) => {
            unimplemented!("Clob conversion not yet implemented")
        }
        DataType::Nested(_v) => {
            unimplemented!("Nested type conversion not yet implemented")
        }
        DataType::Enum(_members, _bits) => {
            unimplemented!("Enum conversion not yet implemented")
        }
        DataType::Struct(_, _) => {
            unimplemented!("Struct conversion not yet implemented")
        }
        DataType::Union(_) => {
            unimplemented!("Union conversion not yet implemented")
        }
        DataType::Blob(_) => {
            unimplemented!("Blob conversion not yet implemented")
        }
        DataType::TinyBlob => {
            unimplemented!("TinyBlob conversion not yet implemented")
        }
        DataType::MediumBlob => {
            unimplemented!("MediumBlob conversion not yet implemented")
        }
        DataType::LongBlob => {
            unimplemented!("LongBlob conversion not yet implemented")
        }
    }
}
