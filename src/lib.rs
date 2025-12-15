use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use bgpkit_parser::{BgpkitParser};
use std::ptr;
use std::io::Read;

pub struct ParserWrapper {
    parser: BgpkitParser<Box<dyn Read + Send>>
}

impl ParserWrapper {
    pub fn is_valid(&self) -> bool {
        true
    }

    pub fn count(&mut self) -> usize {
        let count = &self.parser.into_iter().count();
        return count;
    }
}

#[repr(C)]
pub struct CMrtRecord {
    pub header: CCommonHeader,
    pub message_type: u16, // just a code for now
}

#[repr(C)]
pub struct CCommonHeader {
    pub timestamp: u32,
    pub microsecond_timestamp: u32, // represent Option<u32> as 0 if None
    pub has_microsecond_timestamp: bool, // explicit flag for Option
    pub entry_type: CEntryType,
    pub entry_subtype: u16,
    pub length: u32,
}

#[repr(u32)]
pub enum CEntryType {
    NULL = 0,
    START = 1,
    DIE = 2,
    I_AM_DEAD = 3,
    PEER_DOWN = 4,
    BGP = 5,
    RIP = 6,
    IDRP = 7,
    RIPNG = 8,
    BGP4PLUS = 9,
    BGP4PLUS_01 = 10,
    OSPFv2 = 11,
    TABLE_DUMP = 12,
    TABLE_DUMP_V2 = 13,
    BGP4MP = 16,
    BGP4MP_ET = 17,
    ISIS = 32,
    ISIS_ET = 33,
    OSPFv3 = 48,
    OSPFv3_ET = 49,
}

impl From<&bgpkit_parser::MrtRecord> for CMrtRecord {
    fn from(record: &bgpkit_parser::MrtRecord) -> Self {
        let header = &record.common_header;
        Self {
            header: CCommonHeader {
                timestamp: header.timestamp,
                microsecond_timestamp: header.microsecond_timestamp.unwrap_or(0),
                has_microsecond_timestamp: header.microsecond_timestamp.is_some(),
                entry_type: unsafe { std::mem::transmute(header.entry_type.clone() as u32) },
                entry_subtype: header.entry_subtype,
                length: header.length,
            },
            message_type: 0,
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bgpkit_parser_new(url: *const c_char) -> *mut ParserWrapper {
    if url.is_null() {
        return ptr::null_mut();
    }

    let c_str = unsafe { CStr::from_ptr(url) };
    let url_str = match c_str.to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };

    let parser = match BgpkitParser::new(url_str) {
        Ok(p) => p,
        Err(_) => return ptr::null_mut(),
    };

    let wrapper = Box::new(ParserWrapper { parser });
    Box::into_raw(wrapper)
}

#[unsafe(no_mangle)]
pub extern "C" fn bgpkit_parser_next(wrapper: *mut ParserWrapper) -> *mut CMrtRecord {
    if wrapper.is_null() {
        return ptr::null_mut();
    }

    let wrapper = unsafe { &mut *wrapper };

    // match wrapper.parser.next_record() {
    //     Ok(record) => {
    //         // Convert MrtRecord to string for C
    //        let s = format!("{:?}", record);
    //         CString::new(s).unwrap().into_raw()
    //     }
    //     Err(_) => ptr::null_mut(), // return NULL on EOF or error
    // }

    match wrapper.parser.next_record() {
        Ok(record) => {
            let record_c = CMrtRecord::from(&record);
            Box::into_raw(Box::new(record_c))
        }
        Err(_) => ptr::null_mut(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn test_bgpkit_parser_new() {
        let url = CString::new("./updates.bz2").unwrap();

        let parser_ptr = bgpkit_parser_new(url.as_ptr());
        assert!(!parser_ptr.is_null(), "Parser pointer should not be null");

        // Safety: `parser_ptr` was created by Rust and not yet freed
        let parser = unsafe { &mut *parser_ptr };
        assert!(parser.is_valid(), "Parser should be valid");

        // Optional cleanup
        unsafe {
            Box::from_raw(parser_ptr);
        }
    }
}
