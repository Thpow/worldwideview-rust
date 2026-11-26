# AIS 2020 Vessel Tracks - Fishing — AIS 2020 Vessel Tracks

WorldWideView Rust data-source package for `arcgis.6a3045150ae3.l0`.

ArcGIS FeatureServer layer 'AIS_2020_Vessel_Tracks' from 'AIS 2020 Vessel Tracks - Fishing'. Aggregated "Fishing" vessel traffic data from a variety of sources, including terrestrial and satellite shipborne Automatic Identification System (AIS) data sources, for 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a3045150ae34feca457c6774bf7017e
- Service: https://services1.arcgis.com/wfNKYeHsOyaFyPw3/arcgis/rest/services/AIS_2020_Vessel_Tracks/FeatureServer
- Layer: `AIS_2020_Vessel_Tracks` (`esriGeometryPolyline`)
- Owner: `geoscienceaustralia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
