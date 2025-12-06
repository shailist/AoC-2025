use log::{debug, info};

#[derive(Debug)]
enum DialRotation {
    Left(i32),
    Right(i32),
}

impl DialRotation {
    fn parse(line: &str) -> Result<Self, String> {
        if line.len() < 2 {
            return Err(format!("line length too short ({})", line.len()));
        }

        let direction_str = &line[0..1];
        let distance_str = &line[1..];

        let distance = distance_str.parse().map_err(|err| {
            format!(
                "failed parsing distance (\"{}\" was not an integer: {})",
                distance_str, err
            )
        })?;

        match direction_str.chars().next() {
            Some('L') => Ok(DialRotation::Left(distance)),
            Some('R') => Ok(DialRotation::Right(distance)),
            other => Err(format!("invalid dial rotation ('{:?}')", other)),
        }
    }
}

#[derive(Debug)]
struct Dial {
    dial: i32,
}

impl Dial {
    const MIN_RANGE: i32 = 0;
    const MAX_RANGE: i32 = 99;

    const _RANGE_SIZE: i32 = Self::MAX_RANGE - Self::MIN_RANGE + 1;

    fn new() -> Dial {
        Dial {
            dial: (Self::_RANGE_SIZE / 2) + Self::MIN_RANGE,
        }
    }

    fn rotate(self: &mut Self, rotation: DialRotation) {
        let offset = match rotation {
            DialRotation::Left(distance) => -distance,
            DialRotation::Right(distance) => distance,
        };
        self.dial = ((self.dial - Self::MIN_RANGE + Self::_RANGE_SIZE + offset)
            % Self::_RANGE_SIZE)
            + Self::MIN_RANGE;
    }
}

pub fn run(input: &mut impl std::io::Read) -> Result<(), String> {
    let mut dial = Dial::new();

    let data = {
        let mut buffer = String::new();
        input.read_to_string(&mut buffer).map_err(|err| format!("failed to read input: {}", err))?;
        buffer
    };

    let mut zero_counter = 0;
    debug!("zero_counter = {}", zero_counter);
    debug!("{:?}", dial);
    for line in data.trim().split('\n') {
        dial.rotate(DialRotation::parse(line)?);
        debug!("{:?}", dial);
        if dial.dial == 0 {
            zero_counter += 1;
            debug!("zero_counter = {}", zero_counter);
        }
    }

    info!("Final dial position: {:?}", dial);
    info!("Number of times dial returned to zero: {}", zero_counter);

    Ok(())
}
