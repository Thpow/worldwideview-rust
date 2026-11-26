# Cyclone Wind Speed

WorldWideView Rust data-source package for `arcgis.ab601266f620.l0`.

ArcGIS FeatureServer layer 'Cyclone_Wind_Speed' from 'Cyclone Mocha Wind speed zone (As of 14 May 2023, 06:30pm MMT)'. Tropical Cyclone MOCHA-23 can have a high humanitarian impact based on the maximum sustained wind speed, exposed population and vulnerability. Data Source: https://www.gdacs.org , https://www.metoc.navy.mil/jtwc/jtwc.html 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab601266f62049c5bb2ec26128b2bdfa
- Service: https://services6.arcgis.com/cNDCgk1JvyCTzUa8/arcgis/rest/services/Cyclone_Wind_Speed/FeatureServer
- Layer: `Cyclone_Wind_Speed` (`esriGeometryPolygon`)
- Owner: `mimuwebgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
