# NOAA HMS Smoke Detection — NOAA Satellite Smoke Detection

WorldWideView Rust data-source package for `arcgis.ab7a5fbd76e3.l0`.

ArcGIS FeatureServer layer 'NOAA_Satellite_Smoke_Detection' from 'NOAA HMS Smoke Detection'. NOAA Satellite Analysis Branch's daily analysis of smoke locations across North America.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab7a5fbd76e3499296350eabf599fc63
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NOAA_Satellite_Smoke_Detection_(v1)/FeatureServer
- Layer: `NOAA_Satellite_Smoke_Detection` (`esriGeometryPolygon`)
- Owner: `NESDIS.SAB_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
