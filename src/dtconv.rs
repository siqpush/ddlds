use sqlparser::ast::{ArrayElemTypeDef, DataType, StructField};
use std::any::Any;
pub fn conv(dt: &DataType) -> String {
    match dt {
        DataType::AnyType => {
            format!("{}", stringify!(Box<dyn Any>))
        }
        DataType::Table(v) => {
            format!("{}", stringify!(Vec<ColumnDef>))
        }
        DataType::NamedTable { name, columns } => name.to_string(),
        DataType::Character(_) => {
            format!("{}", stringify!(char))
        }
        DataType::Char(_) => {
            format!("{}", stringify!(char))
        }
        DataType::CharacterVarying(_) => {
            format!("{}", stringify!(char))
        }
        DataType::CharVarying(_) => {
            format!("{}", stringify!(char))
        }
        DataType::Varchar(_) => {
            format!("{}", stringify!(String))
        }
        DataType::Nvarchar(_) => {
            format!("{}", stringify!(String))
        }
        DataType::Uuid => {
            format!("{}", stringify!(Uuid))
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
        DataType::Binary(_) => {
            format!("{}", stringify!(Vec<u8>))
        }
        DataType::Varbinary(_) => {
            format!("{}", stringify!(Vec<u8>))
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
        DataType::Bytes(b) => match b {
            Some(b) => {
                format!("[u8; {b}]")
            }
            None => {
                format!("{}", stringify!(Vec<u8>))
            }
        },
        DataType::Numeric(_) => {
            format!("{}", stringify!(f64))
        }
        DataType::Decimal(_) => {
            format!("{}", stringify!(f64))
        }
        DataType::DecimalUnsigned(_) => {
            format!("{}", stringify!(f64))
        }
        DataType::BigNumeric(_) => {
            format!("{}", stringify!(i128))
        }
        DataType::BigDecimal(_) => {
            format!("{}", stringify!(f64))
        }
        DataType::Dec(_) => {
            format!("{}", stringify!(f64))
        }
        DataType::DecUnsigned(_) => {
            format!("{}", stringify!(f64))
        }
        DataType::Float(_) => {
            format!("{}", stringify!(f32))
        }
        DataType::FloatUnsigned(_) => {
            format!("{}", stringify!(f32))
        }
        DataType::TinyInt(_) => {
            format!("{}", stringify!(i8))
        }
        DataType::TinyIntUnsigned(_) => {
            format!("{}", stringify!(u8))
        }
        DataType::UTinyInt => {
            format!("{}", stringify!(u8))
        }
        DataType::Int2(_) => {
            format!("{}", stringify!(i16))
        }
        DataType::Int2Unsigned(_) => {
            format!("{}", stringify!(u16))
        }
        DataType::SmallInt(_) => {
            format!("{}", stringify!(i16))
        }
        DataType::SmallIntUnsigned(_) => {
            format!("{}", stringify!(u16))
        }
        DataType::USmallInt => {
            format!("{}", stringify!(u16))
        }
        DataType::MediumInt(_) => {
            format!("{}", stringify!(i32))
        }
        DataType::MediumIntUnsigned(_) => {
            format!("{}", stringify!(u32))
        }
        DataType::Int(_) => {
            format!("{}", stringify!(i32))
        }
        DataType::Int4(_) => {
            format!("{}", stringify!(i32))
        }
        DataType::Int8(_) => {
            format!("{}", stringify!(i64))
        }
        DataType::Int16 => {
            format!("{}", stringify!(i128))
        }
        DataType::Int32 => {
            format!("{}", stringify!(i32))
        }
        DataType::Int64 => {
            format!("{}", stringify!(i64))
        }
        DataType::Int128 => {
            format!("{}", stringify!(i128))
        }
        DataType::Int256 => {
            format!("{}", stringify!(i128))
        }
        DataType::Integer(_) => {
            format!("{}", stringify!(i32))
        }
        DataType::IntUnsigned(_) => {
            format!("{}", stringify!(u32))
        }
        DataType::Int4Unsigned(_) => {
            format!("{}", stringify!(u32))
        }
        DataType::IntegerUnsigned(_) => {
            format!("{}", stringify!(u32))
        }
        DataType::HugeInt => {
            format!("{}", stringify!(i128))
        }
        DataType::UHugeInt => {
            format!("{}", stringify!(u128))
        }
        DataType::UInt8 => {
            format!("{}", stringify!(u8))
        }
        DataType::UInt16 => {
            format!("{}", stringify!(u16))
        }
        DataType::UInt32 => {
            format!("{}", stringify!(u32))
        }
        DataType::UInt64 => {
            format!("{}", stringify!(u64))
        }
        DataType::UInt64 => {
            format!("{}", stringify!(u64))
        }
        DataType::UInt128 => {
            format!("{}", stringify!(u128))
        }
        DataType::UInt256 => {
            format!("{}", stringify!(u128))
        }
        DataType::BigInt(_) => {
            format!("{}", stringify!(i128))
        }
        DataType::BigIntUnsigned(_) => {
            format!("{}", stringify!(u128))
        }
        DataType::UBigInt => {
            format!("{}", stringify!(u128))
        }
        DataType::Int8Unsigned(_) => {
            format!("{}", stringify!(u8))
        }
        DataType::Signed => {
            format!("{}", stringify!(i32))
        }
        DataType::SignedInteger => {
            format!("{}", stringify!(i32))
        }
        DataType::Unsigned => {
            format!("{}", stringify!(u32))
        }
        DataType::UnsignedInteger => {
            format!("{}", stringify!(u32))
        }
        DataType::Float4 => {
            format!("{}", stringify!(f32))
        }
        DataType::Float32 => {
            format!("{}", stringify!(f32))
        }
        DataType::Float64 => {
            format!("{}", stringify!(f64))
        }
        DataType::Real => {
            format!("{}", stringify!(f64))
        }
        DataType::RealUnsigned => {
            format!("{}", stringify!(f64))
        }
        DataType::Float8 => {
            format!("{}", stringify!(f8))
        }
        DataType::Double(_) => {
            format!("{}", stringify!(f64))
        }
        DataType::DoubleUnsigned(_) => {
            format!("{}", stringify!(f64))
        }
        DataType::DoublePrecision => {
            format!("{}", stringify!(f64))
        }
        DataType::DoublePrecisionUnsigned => {
            format!("{}", stringify!(u64))
        }
        DataType::Bool => {
            format!("{}", stringify!(bool))
        }
        DataType::Boolean => {
            format!("{}", stringify!(bool))
        }
        DataType::Date => {
            format!("{}", stringify!(chrono::NaiveDate))
        }
        DataType::Date32 => {
            format!("{}", stringify!(i32))
        }
        DataType::Time(_, _) => {
            format!("{}", stringify!(chrono::NaiveTime))
        }
        DataType::Datetime(_) => {
            format!("{}", stringify!(chrono::NaiveDateTime))
        }
        DataType::Datetime64(_, _) => {
            format!("{}", stringify!(chrono::NaiveDateTime))
        }
        DataType::Timestamp(_, _) => {
            format!("{}", stringify!(chrono::NaiveDateTime))
        }
        DataType::TimestampNtz(_) => {
            format!("{}", stringify!(chrono::NaiveDateTime))
        }
        DataType::Interval { .. } => {
            format!("{}", stringify!(chrono::Duration))
        }
        DataType::JSON => {
            format!("{}", stringify!(serde_json::Value))
        }
        DataType::JSONB => {
            format!("{}", stringify!(serde_json::Value))
        }
        DataType::Regclass => {
            format!("{}", stringify!(String))
        }
        DataType::Text => {
            format!("{}", stringify!(String))
        }
        DataType::TinyText => {
            format!("{}", stringify!(String))
        }
        DataType::MediumText => {
            format!("{}", stringify!(String))
        }
        DataType::LongText => {
            format!("{}", stringify!(String))
        }
        DataType::String(_) => {
            format!("{}", stringify!(String))
        }
        DataType::FixedString(_) => {
            format!("{}", stringify!(String))
        }
        DataType::Bytea => {
            format!("{}", stringify!(Vec<u8>))
        }
        DataType::Bit(_) => {
            format!("{}", stringify!(u8))
        }
        DataType::BitVarying(_) => {
            format!("{}", stringify!(u8))
        }
        DataType::VarBit(_) => {
            format!("{}", stringify!(u8))
        }
        DataType::Custom(n, _) => n.to_string(),
        DataType::Array(array_type) => match array_type {
            ArrayElemTypeDef::AngleBracket(v) => format!("Vec<{}>", conv(v)),
            ArrayElemTypeDef::SquareBracket(v, Some(size)) => format!("[{};{size}]", conv(v)),
            ArrayElemTypeDef::SquareBracket(v, None) => format!("Vec<{}>", conv(v)),
            ArrayElemTypeDef::Parenthesis(v) => format!("Vec<{}>", conv(v)),
            ArrayElemTypeDef::None => unimplemented!("adding Generics not yet implemented"),
        },
        DataType::Map(k, v) => {
            format!("HashMap<{}, {}>", conv(k), conv(v))
        }
        DataType::Tuple(a) => {
            let tuple_elements = a
                .iter()
                .map(|arg0: &StructField| conv(&arg0.field_type))
                .collect::<Vec<String>>()
                .join(", ");
            format!("({})", tuple_elements)
        }
        DataType::Nested(v) => {
            unimplemented!("Nested type conversion not yet implemented")
        }
        DataType::Enum(members, bits) => {
            unimplemented!("Enum conversion not yet implemented")
        }
        DataType::Set(v) => {
            let set_elements = v
                .iter()
                .map(|arg0| conv(&DataType::AnyType))
                .collect::<Vec<String>>()
                .join(", ");
            format!("HashSet<{}>", set_elements)
        }
        DataType::Struct(_, _) => {
            unimplemented!("Struct conversion not yet implemented")
        }
        DataType::Union(_) => {
            unimplemented!("Union conversion not yet implemented")
        }
        DataType::Nullable(v) => {
            format!("Option<{}>", conv(v.as_ref()))
        }
        DataType::LowCardinality(v) => {
            conv(v.as_ref())
        }
        DataType::Unspecified => {
            unimplemented!("Unspecified type conversion not yet implemented")
        }
        DataType::Trigger => {
            unimplemented!("Trigger type conversion not yet implemented")
        }
        DataType::GeometricType(v) => {
            unimplemented!("Geometric type conversion not yet implemented")
        }
        DataType::TsVector => {
            unimplemented!("TsVector type conversion not yet implemented")
        }
        DataType::TsQuery => {
            unimplemented!("TsQuery type conversion not yet implemented")
        }
    }
}
