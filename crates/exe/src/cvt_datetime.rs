//! `CVT_string_to_datetime` (cvt.cpp): a string read as a DATE, a TIME
//! or a TIMESTAMP, with the civil-date arithmetic it stands on. Here -
//! below the wire server, which wrote it and still uses it - so that the
//! executor's assignments can make the same conversion.

/// Civil date from an MJD day number (day 0 = 1858-11-17) - Howard
/// Hinnant's civil-from-days, the same math the ods renderer uses.
pub fn civil_of(days: i32) -> (i32, u32, u32) {
    let z = days as i64 - 40587 + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y } as i32, m, d)
}

/// The inverse: MJD day number from a civil date (days-from-civil).
pub fn days_of_civil(y: i32, m: u32, d: u32) -> i32 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146097 + doe - 719468 + 40587) as i32
}

/// What CVT_string_to_datetime is asked to produce.
#[derive(Clone, Copy, PartialEq)]
pub enum ExpectTemporal {
    Date,
    Time,
    Timestamp,
}

pub const CVT_MONTHS: [&str; 12] = [
    "JANUARY", "FEBRUARY", "MARCH", "APRIL", "MAY", "JUNE", "JULY", "AUGUST", "SEPTEMBER",
    "OCTOBER", "NOVEMBER", "DECEMBER",
];

/// The engine's arbitrary-string-to-datetime grammar
/// (CVT_string_to_datetime, cvt.cpp:677), ported arm for arm and pinned
/// against measured vectors: the three date components in any order
/// decided by the first token's shape (4+ digits leads YMD, a leading
/// English month M-D-Y, a middle one D-M-Y, a `.` separator D-M-Y, else
/// the US M-D-Y); one CONSISTENT separator from `/ - .` or whitespace;
/// month names by >=3-letter prefix in the first two positions only;
/// 2-digit years slid into the nearest 50-year window and a missing year
/// defaulting to the current one; the specials NOW / TODAY / TOMORROW /
/// YESTERDAY (whole-string, case-insensitive - only where
/// `allow_special`, and only NOW for a TIME); times as HH:MM[:SS[.ffff]]
/// (minutes REQUIRED, the fraction at most 4 digits, `.` after minutes
/// jumping straight to the fraction); a DATE refuses any time portion;
/// impossible dates caught by round-trip (29-Feb-1995); years 1..9999.
/// A trailing TIMEZONE the engine would parse is REFUSED here (recorded
/// boundary - fc keeps no zone database on this path). `now` is the
/// clock for the specials and the year default. None = the engine's
/// 22018.
pub fn string_to_datetime(
    s: &str,
    expect: ExpectTemporal,
    now: (i32, u32),
    allow_special: bool,
) -> Option<(i32, u32)> {
    string_to_datetime_why(s, expect, now, allow_special).ok()
}

/// Why a string is no date-time ([string_to_datetime_why]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CvtFail {
    /// the engine's 22018 "conversion error from string"
    Conv,
    /// a date read whole whose YEAR is outside 1..9999: 22008 "value
    /// exceeds the range for valid dates" (or "timestamps")
    Range,
}

/// [string_to_datetime], saying why a string fails. The year range is
/// judged BEFORE the day and the month's lower bound (measured on 2182:
/// `'0000-01-01'`, `'0000-02-30'`, `'0000-01-32'`, `'0000-00-01'`,
/// `'000-01-01'`, `'1-JAN-0000'`, `'01.01.0000'` into a DATE are all the
/// range error, `'0000-13-01'` and `'10000-01-01'` the conversion error,
/// and a DATE string with a time part the conversion error whatever its
/// year).
pub fn string_to_datetime_why(
    s: &str,
    expect: ExpectTemporal,
    now: (i32, u32),
    allow_special: bool,
) -> Result<(i32, u32), CvtFail> {
    let b = s.as_bytes();
    let end = b.len();
    let mut p = 0usize;

    // component i: 0 Year, 1 Month, 2 Day, 3 Hours, 4 Minutes, 5 Seconds,
    // 6 Thou. description[i]: digits counted, -1 an English month, 0 missing.
    let mut components = [0u32; 7];
    let mut description = [0i32; 7];
    let start = if expect == ExpectTemporal::Time { 3 } else { 0 };
    let mut have_english_month = false;
    let mut date_sep: u8 = 0;

    let mut i = start;
    while i < 7 {
        while p < end && (b[p] == b' ' || b[p] == b'\t') {
            p += 1;
        }
        if p == end {
            break;
        }
        let c = b[p].to_ascii_uppercase();
        let n: u32;
        if c.is_ascii_digit() {
            let mut v: u32 = 0;
            let mut precision = 0i32;
            while p < end && b[p].is_ascii_digit() {
                // the engine folds into a USHORT; the precision checks
                // below refuse an overlong run before the wrap can matter
                v = (v.wrapping_mul(10)).wrapping_add((b[p] - b'0') as u32) & 0xFFFF;
                p += 1;
                precision += 1;
            }
            description[i] = precision;
            n = v;
        } else if c.is_ascii_uppercase() && !have_english_month && i - start < 2 {
            // collect up to sizeof(YESTERDAY) letters
            let mut temp = String::new();
            while p < end && temp.len() < 10 {
                let c = b[p].to_ascii_uppercase();
                if !c.is_ascii_uppercase() {
                    break;
                }
                temp.push(c as char);
                p += 1;
            }
            // at least 3 characters for a month name
            if temp.len() < 3 {
                return Err(CvtFail::Conv);
            }
            // month names are only allowed in the first two positions
            let month = if i < 2 {
                CVT_MONTHS.iter().position(|m| m.starts_with(&temp))
            } else {
                None
            };
            match month {
                Some(mi) => {
                    description[i] = -1;
                    have_english_month = true;
                    n = mi as u32 + 1;
                }
                None => {
                    // a special date verb: the WHOLE string, first
                    // position, and NOTHING BUT BLANKS AFTER IT.
                    //
                    // This arm used to let exactly ONE junk character
                    // ride free, on a reading of the engine's tail scan
                    // (cvt.cpp `while (++p < end)`) that said 'TODAY.'
                    // converts.  RE-MEASURED 2026-09-20 against the live
                    // Firebird 6.0 (LI-T6.0.0.2179, 1c9d56b): it does
                    // not.  `CAST('TODAY.' AS DATE)`, `INSERT INTO ZZ
                    // VALUES (1,'TODAY.')` and `TS LIKE 'TODAY.'` all
                    // raise 22018, while `'TODAY '`, `'TODAY  '`,
                    // `'TODAY<tab>'` and `'todaY'` all convert and
                    // `'TODAY,'` raises.  `serve-real-temporaldml.sh`
                    // had been RED on exactly this row since the claim
                    // was written (confirmed against the previous
                    // binary, so it is not this chunk's regression).
                    if !allow_special || i != start {
                        return Err(CvtFail::Conv);
                    }
                    while p < end {
                        if b[p] != b' ' && b[p] != b'\t' && b[p] != 0 {
                            return Err(CvtFail::Conv);
                        }
                        p += 1;
                    }
                    let (nd, nt) = now;
                    if temp == "NOW" {
                        return Ok((nd, nt));
                    }
                    if expect == ExpectTemporal::Time {
                        return Err(CvtFail::Conv);
                    }
                    return match temp.as_str() {
                        "TODAY" => Ok((nd, 0)),
                        "TOMORROW" => Ok((nd + 1, 0)),
                        "YESTERDAY" => Ok((nd - 1, 0)),
                        _ => Err(CvtFail::Conv),
                    };
                }
            }
        } else {
            // a non-digit, non-letter start: after a timestamp's date the
            // engine reads a TIMEZONE here; fc refuses it below (boundary)
            if expect == ExpectTemporal::Date || i != 3 {
                return Err(CvtFail::Conv);
            }
            break;
        }
        components[i] = n;

        let mut had_space = false;
        while p < end && (b[p] == b' ' || b[p] == b'\t') {
            p += 1;
            had_space = true;
        }
        if p == end {
            i += 1; // this component was read
            break;
        }

        if i <= 1 {
            // the FIRST separator fixes the family; a mismatch refuses
            let mut advanced = false;
            if date_sep == 0
                || (date_sep != b' ' && b[p] == date_sep)
                || (date_sep == b' ' && had_space)
            {
                if date_sep != b' ' && matches!(b[p], b'/' | b'-' | b'.') {
                    date_sep = b[p];
                    p += 1;
                    advanced = true;
                } else if had_space {
                    date_sep = b' ';
                    advanced = true;
                }
            }
            if !advanced {
                return Err(CvtFail::Conv);
            }
        } else if i == 2 {
            // day to hours: the whitespace already skipped is the separator
        } else if (3..=5).contains(&i) {
            if b[p] == b':' {
                p += 1;
            } else if b[p] == b'.' {
                p += 1;
                i = 5; // the next component is 6, the fraction
            } else {
                i = 7;
                break;
            }
        } else if i == 6 {
            i += 1;
            break;
        }
        i += 1;
    }

    // at least two components
    if (i as i32) - (start as i32) - 1 < 1 {
        return Err(CvtFail::Conv);
    }
    let last = i - 1; // the last component read
    // dates cannot have a time portion
    if expect == ExpectTemporal::Date && last > 2 {
        return Err(CvtFail::Conv);
    }
    // no random trash after the recognized string (a trailing timezone
    // the engine would accept refuses here too - the recorded boundary)
    while p < end {
        if b[p] != b' ' && b[p] != b'\t' && b[p] != 0 {
            return Err(CvtFail::Conv);
        }
        p += 1;
    }

    let date_days: i32;
    // A year outside 1..=9999 is 22008, judged before the day and the
    // month's lower bound but AFTER the time part: the engine checks a
    // timestamp's time components first (measured on 2182:
    // '0000-01-01 25:00', '0000-01-01 10:60', '0000-01-01 10' and
    // '0000-02-30 25:00' are 22018; '0000-01-01 10:00:00:00' is 22008).
    let mut out_of_range = false;
    if expect != ExpectTemporal::Time {
        // figure out what format the user typed the date in
        let (py, pm, pd) = if description[0] >= 3 {
            (0usize, 1usize, 2usize)
        } else if description[0] == -1 {
            (2, 0, 1)
        } else if description[1] == -1 {
            (2, 1, 0)
        } else if date_sep == b'.' {
            (2, 1, 0)
        } else {
            (2, 0, 1)
        };
        if description[py] > 4
            || description[pm] > 2
            || description[pm] == 0
            || description[pd] > 2
            || description[pd] <= 0
        {
            return Err(CvtFail::Conv);
        }
        let mut year = components[py] as i32;
        let month = components[pm];
        let day = components[pd];
        let (cur_y, _, _) = civil_of(now.0);
        if description[py] == 0 {
            year = cur_y;
        } else if description[py] <= 2 {
            // 2-digit years slide into the nearest 50-year window
            let tm_year = cur_y - 1900;
            if year < (tm_year - 50).rem_euclid(100) {
                year += 2000;
            } else {
                year += 1900;
            }
        }
        // round-trip to reject impossible dates (Feb 30, month 13), and
        // the engine's own year range
        if month > 12 {
            return Err(CvtFail::Conv);
        }
        if !(1..=9999).contains(&year) {
            out_of_range = true;
            date_days = 0;
        } else {
            if month == 0 || day == 0 {
                return Err(CvtFail::Conv);
            }
            date_days = days_of_civil(year, month, day);
            if civil_of(date_days) != (year, month, day) {
                return Err(CvtFail::Conv);
            }
        }
    } else {
        date_days = 0;
    }

    let mut time_units: u32 = 0;
    if last > 2 {
        let h = components[3];
        let m = components[4];
        let sec = components[5];
        if h > 23
            || m > 59
            || sec > 59
            || description[3] > 2
            || description[3] == 0
            || description[4] > 2
            || description[4] == 0
            || description[5] > 2
            || description[6] > 4
        {
            return Err(CvtFail::Conv);
        }
        let mut thou = components[6];
        let mut d6 = description[6];
        while d6 < 4 {
            thou *= 10;
            d6 += 1;
        }
        time_units = ((h * 60 + m) * 60 + sec) * 10000 + thou;
    } else if expect == ExpectTemporal::Time {
        return Err(CvtFail::Conv);
    }
    if out_of_range {
        return Err(CvtFail::Range);
    }

    Ok((date_days, time_units))
}
