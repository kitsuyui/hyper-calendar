//! `DateFields::leap_day`, through the dynamic interface and on the typed
//! Gregorian calendar: refused by a calendar that never repeats a day
//! number, kept by one that does.
//!
//! The flag marks the intercalary repetition of a day, as `Month::leap`
//! marks an intercalary month. The Gregorian calendar has no such day, so
//! fields that set it name a day the calendar lacks. The Discordian
//! calendar has one, St. Tib's Day, the repetition of Chaos 59 that falls
//! on 29 February, and its path through the adapter must not change.

use hc_calendar::{Calendar, CalendarError, DateFields, DynAdapter, DynCalendar};
use hc_calendars_solar::gregorian as solar;
use hc_calendars_solar::{DiscordianCalendar, GregorianCalendar};

#[test]
fn the_gregorian_calendar_refuses_a_leap_day() {
    let gregorian = DynAdapter::new(GregorianCalendar);
    let ordinary = DateFields::ymd(2026, 3, 15);
    assert_eq!(
        gregorian.fields_to_fixed(&ordinary),
        solar::to_fixed(2026, 3, 15)
    );
    assert_eq!(
        gregorian.fields_to_fixed(&ordinary.as_leap_day()),
        Err(CalendarError::DayOutOfRange)
    );
    // 29 February is an ordinary day with its own number, not the
    // repetition of another, so the flag is refused there as well.
    let leap_year_day = DateFields::ymd(2024, 2, 29);
    assert_eq!(
        gregorian.fields_to_fixed(&leap_year_day),
        solar::to_fixed(2024, 2, 29)
    );
    assert_eq!(
        gregorian.fields_to_fixed(&leap_year_day.as_leap_day()),
        Err(CalendarError::DayOutOfRange)
    );
}

#[test]
fn a_refusal_the_calendar_already_gave_is_unchanged() {
    // Fields the calendar refuses without the flag are refused the same
    // way with it: the flag adds a refusal and replaces none.
    let gregorian = DynAdapter::new(GregorianCalendar);
    for fields in [
        DateFields::ymd(2023, 2, 29),
        DateFields::ymd(2023, 13, 1),
        DateFields::ymd_leap_month(2026, 3, 15),
        DateFields::new(2026),
    ] {
        let refusal = gregorian.fields_to_fixed(&fields);
        assert!(refusal.is_err(), "{fields:?}");
        assert_eq!(
            gregorian.fields_to_fixed(&fields.as_leap_day()),
            refusal,
            "{fields:?}"
        );
    }
}

#[test]
fn the_typed_gregorian_calendar_refuses_a_leap_day_itself() {
    // Called directly, with no adapter in between, the calendar gives the
    // same answers: the refusal is its own.
    for (year, month, day) in [(2026, 3, 15), (2024, 2, 29)] {
        let ordinary = DateFields::ymd(year, month, day);
        let date = GregorianCalendar.from_fields(&ordinary).unwrap();
        assert_eq!(
            GregorianCalendar.to_fixed(date),
            solar::to_fixed(year, month, day)
        );
        assert_eq!(GregorianCalendar.to_fields(date), Ok(ordinary));
        assert_eq!(
            GregorianCalendar.from_fields(&ordinary.as_leap_day()),
            Err(CalendarError::DayOutOfRange),
            "{year}-{month}-{day}"
        );
    }

    // Fields refused without the flag keep the refusal they had.
    for fields in [
        DateFields::ymd(2023, 2, 29),
        DateFields::ymd(2023, 13, 1),
        DateFields::ymd_leap_month(2026, 3, 15),
        DateFields::new(2026),
    ] {
        let refusal = GregorianCalendar.from_fields(&fields);
        assert!(refusal.is_err(), "{fields:?}");
        assert_eq!(
            GregorianCalendar.from_fields(&fields.as_leap_day()),
            refusal,
            "{fields:?}"
        );
    }
}

#[test]
fn st_tibs_day_still_converts_both_ways() {
    let discordian = DynAdapter::new(DiscordianCalendar);
    let leap_day = solar::to_fixed(2024, 2, 29).unwrap();
    let fields = discordian.fixed_to_fields(leap_day).unwrap();
    assert!(fields.leap_day);
    assert_eq!(fields.month.map(|month| month.ordinal), Some(1));
    assert_eq!(fields.day, Some(59));
    assert_eq!(discordian.fields_to_fixed(&fields), Ok(leap_day));

    // The same fields without the flag are Chaos 59 itself, the day before.
    let mut chaos_59 = fields;
    chaos_59.leap_day = false;
    assert_eq!(
        discordian.fields_to_fixed(&chaos_59),
        solar::to_fixed(2024, 2, 28)
    );

    // A year without a St. Tib's Day refuses it, as it did before.
    let mut next_year = fields;
    next_year.year += 1;
    assert_eq!(
        discordian.fields_to_fixed(&next_year),
        Err(CalendarError::DayOutOfRange)
    );
}

#[test]
fn every_day_of_a_leap_cycle_goes_through_the_adapter_unchanged() {
    // Fields a calendar wrote itself convert back to the day they came
    // from, the flag set or not: four years around a St. Tib's Day.
    let discordian = DynAdapter::new(DiscordianCalendar);
    let gregorian = DynAdapter::new(GregorianCalendar);
    let start = solar::to_fixed(2023, 1, 1).unwrap().0;
    let end = solar::to_fixed(2027, 1, 1).unwrap().0;
    let mut repeated_days = 0;
    for rd in start..end {
        let day = hc_calendar::Rd(rd);
        let fields = discordian.fixed_to_fields(day).unwrap();
        assert_eq!(discordian.fields_to_fixed(&fields), Ok(day), "rd {rd}");
        repeated_days += u32::from(fields.leap_day);
        let fields = gregorian.fixed_to_fields(day).unwrap();
        assert!(!fields.leap_day, "rd {rd}");
        assert_eq!(gregorian.fields_to_fixed(&fields), Ok(day), "rd {rd}");
    }
    assert_eq!(repeated_days, 1);
}
