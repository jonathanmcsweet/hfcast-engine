#![cfg(feature = "embedded-coefficients")]

use hfcast::api::{self, FoF2Model, Ionosphere, Request, Site, Task};
use hfcast::deck::build_deck;
use hfcast::fuzz::fuzz_cases;
use hfcast::voacap::{data::embedded_root, output::render};

#[test]
fn unclassified_edp_ray_returns_an_error() {
    let mut case = fuzz_cases(501992, 1).remove(0);
    case.fprob = None;
    let deck = build_deck(&case).unwrap();
    let error = render(
        &embedded_root(),
        &case,
        &deck,
        Default::default(),
        Default::default(),
    )
    .unwrap_err();
    assert!(error.contains("cannot classify"), "{error}");

    let mut request = Request {
        tx: Site {
            name: case.id.clone(),
            lat_deg: case.from_lat,
            lon_deg: case.from_lon,
        },
        rx: Site {
            name: case.rx_label.clone(),
            lat_deg: case.to_lat,
            lon_deg: case.to_lon,
        },
        month: case.month,
        year: case.year,
        ssn: case.ssn,
        power_watts: case.watts,
        freqs_mhz: case.freqs_mhz.clone(),
        required_snr_db: case.required_snr_db,
        noise_dbw: case.noise_dbw,
        fof2: FoF2Model::Ccir,
        layer_multipliers: case.fprob(),
        tx_antennas: case.tx_antennas.clone(),
        rx_antennas: case.rx_antennas.clone(),
        ionosphere: Ionosphere {
            profile: case.edp.clone(),
            ..Default::default()
        },
        model: Default::default(),
        numerics: Default::default(),
    };
    for task in [Task::Systems, Task::AllModes, Task::Luf] {
        for result in [
            api::predict(&embedded_root(), &request, task).map(|_| ()),
            api::listing(&embedded_root(), &request, task).map(|_| ()),
        ] {
            let error = result.unwrap_err();
            assert!(error.contains("cannot classify"), "{error}");
        }
    }
    request
        .ionosphere
        .profile
        .as_mut()
        .unwrap()
        .fnsq
        .iter_mut()
        .for_each(|density| *density *= 0.1);
    assert!(api::predict(&embedded_root(), &request, Task::Systems).is_ok());
    request.ionosphere.profile = None;
    assert!(api::predict(&embedded_root(), &request, Task::Systems).is_ok());
}
