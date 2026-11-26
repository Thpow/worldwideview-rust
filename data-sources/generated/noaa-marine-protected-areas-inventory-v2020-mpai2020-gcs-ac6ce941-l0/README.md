# NOAA Marine Protected Areas Inventory (v2020) : MPAI2020_GCS

WorldWideView Rust data-source package for `arcgis.ac6ce941087a.l0`.

ArcGIS FeatureServer layer 'MPAI2020_GCS' from 'NOAA Marine Protected Areas Inventory (v2020) '. The NOAA MPA Inventory represents a collection of data compiled from federal, state, tribal and territorial entities to provide a publicly available source of comprehensive information on place-based marine conservation efforts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac6ce941087a4d26a5b5ba60e672cc7d
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/MPAI_2020_WMS/FeatureServer
- Layer: `MPAI2020_GCS` (`esriGeometryPolygon`)
- Owner: `Mimi.Diorio_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
