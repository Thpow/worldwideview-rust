# AIS Base Stations

WorldWideView Rust data-source package for `arcgis.8383640cd72e.l0`.

ArcGIS FeatureServer layer 'AIS Base Stations' from 'AIS Base Stations'. AIS base stations are shore-based radio transceivers used to communicate navigation messages with maritime vessels that are within range.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8383640cd72e463caa77d230978c24bd
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/AISBaseStations/FeatureServer
- Layer: `AIS Base Stations` (`esriGeometryPoint`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
