# Cyclone Mocha Observed Locations — Cyclone Track Point

WorldWideView Rust data-source package for `arcgis.0f4848b0a1eb.l0`.

ArcGIS FeatureServer layer 'Cyclone_Track_Point' from 'Cyclone Mocha Observed Locations'. Tropical Cyclone MOCHA-23 can have a high humanitarian impact based on the maximum sustained wind speed, exposed population and vulnerability. Data Source: https://www.gdacs.org , https://www.metoc.navy.mil/jtwc/jtwc.html 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0f4848b0a1eb4c10a98e0a9f65658048
- Service: https://services6.arcgis.com/cNDCgk1JvyCTzUa8/arcgis/rest/services/Cyclone_Track_Point/FeatureServer
- Layer: `Cyclone_Track_Point` (`esriGeometryPoint`)
- Owner: `mimuwebgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
