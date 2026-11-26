# Cyclone Mocha Track

WorldWideView Rust data-source package for `arcgis.9c11f367acbe.l0`.

ArcGIS FeatureServer layer 'Shape_1000970_15_LINE' from 'Cyclone Mocha Track'. Tropical Cyclone MOCHA-23 can have a high humanitarian impact based on the maximum sustained wind speed, exposed population and vulnerability. Data Source: Forecast Cyclone Track: https://www.gdacs.org, https://www.metoc.navy.mil/jtwc/jtwc.html 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c11f367acbe4dc4aa332427aaec76ec
- Service: https://services6.arcgis.com/cNDCgk1JvyCTzUa8/arcgis/rest/services/Shape_1000970_15_LINE/FeatureServer
- Layer: `Shape_1000970_15_LINE` (`esriGeometryPolyline`)
- Owner: `mimuwebgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
