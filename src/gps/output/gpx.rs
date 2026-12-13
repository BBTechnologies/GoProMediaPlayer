use std::fs::File;
use anyhow::Result;
use quick_xml::Writer;
use quick_xml::events::{BytesDecl, BytesStart, BytesEnd, BytesText, Event};
use crate::gps::models::gps_point::GpsPoint;
use crate::gps::output::{GpsOutput};

pub struct GpxOutput {
    writer: Writer<File>,
}

impl GpxOutput {
    pub fn new(filename: &str) -> Result<Self> {
        let file = File::create(filename)?;
        let mut writer = Writer::new(file);

        // XML declaration
        writer.write_event(Event::Decl(
            BytesDecl::new("1.0", Some("UTF-8"), None)
        ))?;

        // GPX root element
        let mut gpx = BytesStart::new("gpx");
        gpx.push_attribute(("version", "1.0"));
        gpx.push_attribute(("creator", "GoProMediaPlayer"));
        gpx.push_attribute((
            "xmlns",
            "http://www.topografix.com/GPX/1/1",
        ));

        writer.write_event(Event::Start(gpx))?;

        // Track
        writer.write_event(Event::Start(
            BytesStart::new("trk")
        ))?;

        // Track segment
        writer.write_event(Event::Start(
            BytesStart::new("trkseg")
        ))?;

        Ok(Self { writer })
    }

    fn write_text_element(
        &mut self,
        name: &str,
        value: &str,
    ) -> Result<()> {
        self.writer.write_event(Event::Start(
            BytesStart::new(name)
        ))?;

        self.writer.write_event(Event::Text(
            BytesText::new(value)
        ))?;

        self.writer.write_event(Event::End(
            BytesEnd::new(name)
        ))?;

        Ok(())
    }
}

impl GpsOutput for GpxOutput {
    fn write_point(&mut self, point: &GpsPoint) -> anyhow::Result<()> {
        // Track point with latitude and longitude
        let mut trkpt = BytesStart::new("trkpt");

        let latitude = point.latitude.to_string();
        let longitude = point.longitude.to_string();

        trkpt.push_attribute(("lat", latitude.as_str()));
        trkpt.push_attribute(("lon", longitude.as_str()));

        self.writer.write_event(Event::Start(trkpt))?;

        // Optional elevation
        if let Some(altitude) = point.altitude {
            self.write_text_element("ele", &altitude.to_string())?;
        }

        // Timestamp
        self.write_text_element("time", &point.timestamp)?;

        self.writer.write_event(Event::End(
            BytesEnd::new("trkpt")
        ))?;

        Ok(())

    }

    fn finish(&mut self) -> anyhow::Result<()> {
        // Close track segment, track and GPX root
        self.writer.write_event(Event::End(
            BytesEnd::new("trkseg")
        ))?;

        self.writer.write_event(Event::End(
            BytesEnd::new("trk")
        ))?;

        self.writer.write_event(Event::End(
            BytesEnd::new("gpx")
        ))?;

        self.writer.get_mut().sync_all()?;

        Ok(())
    }
}