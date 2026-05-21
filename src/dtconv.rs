use sqlparser::ast::{ArrayElemTypeDef, DataType, StructField};
pub fn conv(dt: &DataType) -> String {
    match dt {
        DataType::AnyType => stringify!(Box<dyn Any>).to_string(),
        DataType::Table(_v) => stringify!(Vec<ColumnDef>).to_string(),
        DataType::NamedTable { name, columns: _ } => name.to_string(),
        DataType::Character(_) => stringify!(char).to_string(),
        DataType::Char(_) => stringify!(char).to_string(),
        DataType::CharacterVarying(_) => stringify!(char).to_string(),
        DataType::CharVarying(_) => stringify!(char).to_string(),
        DataType::Varchar(_) => stringify!(String).to_string(),
        DataType::Nvarchar(_) => stringify!(String).to_string(),
        DataType::Uuid => stringify!(Uuid).to_string(),
        DataType::CharacterLargeObject(_) => {
            unimplemented!("CharacterLargeObject conversion not yet implemented")
        }
        DataType::CharLargeObject(_) => {
            unimplemented!("CharLargeObject conversion not yet implemented")
        }
        DataType::Clob(_) => {
            unimplemented!("Clob conversion not yet implemented")
        }
        DataType::Binary(_) => stringify!(Vec<u8>).to_string(),
        DataType::Varbinary(_) => stringify!(Vec<u8>).to_string(),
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
            None => stringify!(Vec<u8>).to_string(),
        },
        DataType::Numeric(_) => stringify!(f64).to_string(),
        DataType::Decimal(_) => stringify!(f64).to_string(),
        DataType::DecimalUnsigned(_) => stringify!(f64).to_string(),
        DataType::BigNumeric(_) => stringify!(i128).to_string(),
        DataType::BigDecimal(_) => stringify!(f64).to_string(),
        DataType::Dec(_) => stringify!(f64).to_string(),
        DataType::DecUnsigned(_) => stringify!(f64).to_string(),
        DataType::Float(_) => stringify!(f32).to_string(),
        DataType::FloatUnsigned(_) => stringify!(f32).to_string(),
        DataType::TinyInt(_) => stringify!(i8).to_string(),
        DataType::TinyIntUnsigned(_) => stringify!(u8).to_string(),
        DataType::UTinyInt => stringify!(u8).to_string(),
        DataType::Int2(_) => stringify!(i16).to_string(),
        DataType::Int2Unsigned(_) => stringify!(u16).to_string(),
        DataType::SmallInt(_) => stringify!(i16).to_string(),
        DataType::SmallIntUnsigned(_) => stringify!(u16).to_string(),
        DataType::USmallInt => stringify!(u16).to_string(),
        DataType::MediumInt(_) => stringify!(i32).to_string(),
        DataType::MediumIntUnsigned(_) => stringify!(u32).to_string(),
        DataType::Int(_) => stringify!(i32).to_string(),
        DataType::Int4(_) => stringify!(i32).to_string(),
        DataType::Int8(_) => stringify!(i64).to_string(),
        DataType::Int16 => stringify!(i128).to_string(),
        DataType::Int32 => stringify!(i32).to_string(),
        DataType::Int64 => stringify!(i64).to_string(),
        DataType::Int128 => stringify!(i128).to_string(),
        DataType::Int256 => stringify!(i128).to_string(),
        DataType::Integer(_) => stringify!(i32).to_string(),
        DataType::IntUnsigned(_) => stringify!(u32).to_string(),
        DataType::Int4Unsigned(_) => stringify!(u32).to_string(),
        DataType::IntegerUnsigned(_) => stringify!(u32).to_string(),
        DataType::HugeInt => stringify!(i128).to_string(),
        DataType::UHugeInt => stringify!(u128).to_string(),
        DataType::UInt8 => stringify!(u8).to_string(),
        DataType::UInt16 => stringify!(u16).to_string(),
        DataType::UInt32 => stringify!(u32).to_string(),
        DataType::UInt64 => stringify!(u64).to_string(),
        DataType::UInt128 => stringify!(u128).to_string(),
        DataType::UInt256 => stringify!(u128).to_string(),
        DataType::BigInt(_) => stringify!(i128).to_string(),
        DataType::BigIntUnsigned(_) => stringify!(u128).to_string(),
        DataType::UBigInt => stringify!(u128).to_string(),
        DataType::Int8Unsigned(_) => stringify!(u8).to_string(),
        DataType::Signed => stringify!(i32).to_string(),
        DataType::SignedInteger => stringify!(i32).to_string(),
        DataType::Unsigned => stringify!(u32).to_string(),
        DataType::UnsignedInteger => stringify!(u32).to_string(),
        DataType::Float4 => stringify!(f32).to_string(),
        DataType::Float32 => stringify!(f32).to_string(),
        DataType::Float64 => stringify!(f64).to_string(),
        DataType::Real => stringify!(f64).to_string(),
        DataType::RealUnsigned => stringify!(f64).to_string(),
        DataType::Float8 => stringify!(f8).to_string(),
        DataType::Double(_) => stringify!(f64).to_string(),
        DataType::DoubleUnsigned(_) => stringify!(f64).to_string(),
        DataType::DoublePrecision => stringify!(f64).to_string(),
        DataType::DoublePrecisionUnsigned => stringify!(u64).to_string(),
        DataType::Bool => stringify!(bool).to_string(),
        DataType::Boolean => stringify!(bool).to_string(),
        DataType::Date => stringify!(chrono::NaiveDate).to_string(),
        DataType::Date32 => stringify!(i32).to_string(),
        DataType::Time(_, _) => stringify!(chrono::NaiveTime).to_string(),
        DataType::Datetime(_) => stringify!(chrono::NaiveDateTime).to_string(),
        DataType::Datetime64(_, _) => stringify!(chrono::NaiveDateTime).to_string(),
        DataType::Timestamp(_, _) => stringify!(chrono::NaiveDateTime).to_string(),
        DataType::TimestampNtz(_) => stringify!(chrono::NaiveDateTime).to_string(),
        DataType::Interval { .. } => stringify!(chrono::Duration).to_string(),
        DataType::JSON => stringify!(serde_json::Value).to_string(),
        DataType::JSONB => stringify!(serde_json::Value).to_string(),
        DataType::Regclass => stringify!(String).to_string(),
        DataType::Text => stringify!(String).to_string(),
        DataType::TinyText => stringify!(String).to_string(),
        DataType::MediumText => stringify!(String).to_string(),
        DataType::LongText => stringify!(String).to_string(),
        DataType::String(_) => stringify!(String).to_string(),
        DataType::FixedString(_) => stringify!(String).to_string(),
        DataType::Bytea => stringify!(Vec<u8>).to_string(),
        DataType::Bit(_) => stringify!(u8).to_string(),
        DataType::BitVarying(_) => stringify!(u8).to_string(),
        DataType::VarBit(_) => stringify!(u8).to_string(),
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
        DataType::Nested(_v) => {
            unimplemented!("Nested type conversion not yet implemented")
        }
        DataType::Enum(_members, _bits) => {
            unimplemented!("Enum conversion not yet implemented")
        }
        DataType::Set(v) => {
            let set_elements = v
                .iter()
                .map(|_arg0| conv(&DataType::AnyType))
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
        DataType::LowCardinality(v) => conv(v.as_ref()),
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
    }
}
