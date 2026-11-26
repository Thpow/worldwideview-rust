# stations ncei — Nexrad

WorldWideView Rust data-source package for `arcgis.dec056e70f91.l0`.

ArcGIS FeatureServer layer 'NEXRAD' from 'stations_ncei'. Insitu Stations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dec056e70f91431b80b1d735da3c6ecc
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/stations_ncei/FeatureServer
- Layer: `NEXRAD` (`esriGeometryPoint`)
- Owner: `william.alvis_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
