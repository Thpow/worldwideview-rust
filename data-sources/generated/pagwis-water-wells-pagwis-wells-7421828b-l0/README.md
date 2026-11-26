# Pagwis Water Wells — Pagwis Wells

WorldWideView Rust data-source package for `arcgis.7421828ba6c4.l0`.

ArcGIS FeatureServer layer 'PAGWIS Wells' from 'PAGWIS Water Wells'. The PAGWIS Water Wells dataset with points representing approximate locations of water wells within Pennsylvania that are recorded in the Pennsylvania Groundwater Information System (PaGWIS) database. In addition to identifying and location information, layer attributes include well use and depth to bedrock (if bedrock was reached). Data does not i

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7421828ba6c448eba7b68db8cf13dc42
- Service: https://services.arcgis.com/CPq7UDkBXVRqtgLR/arcgis/rest/services/PAGWISWaterWells/FeatureServer
- Layer: `PAGWIS Wells` (`esriGeometryPoint`)
- Owner: `RA_NRARCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
