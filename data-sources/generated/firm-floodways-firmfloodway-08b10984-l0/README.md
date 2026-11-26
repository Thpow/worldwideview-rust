# FIRM Floodways — FIRM Floodway

WorldWideView Rust data-source package for `arcgis.08b109844c92.l0`.

ArcGIS FeatureServer layer 'FIRMFloodway' from 'FIRM Floodways'. FEMA Flood Insurance Rate Map (FIRM) Floodways in unincorporated Lee County, Florida

- ArcGIS item: https://www.arcgis.com/home/item.html?id=08b109844c924d67a56dd8129801c8df
- Service: https://services2.arcgis.com/LvWGAAhHwbCJ2GMP/arcgis/rest/services/FIRMFloodway/FeatureServer
- Layer: `FIRMFloodway` (`esriGeometryPolygon`)
- Owner: `LeeCountyFLGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
