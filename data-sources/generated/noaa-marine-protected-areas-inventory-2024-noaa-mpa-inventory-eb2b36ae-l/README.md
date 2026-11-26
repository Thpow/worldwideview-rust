# NOAA Marine Protected Areas Inventory 2024 — NOAA MPA Inventory

WorldWideView Rust data-source package for `arcgis.eb2b36aecb00.l0`.

ArcGIS FeatureServer layer 'NOAA_MPA_Inventory' from 'NOAA Marine Protected Areas Inventory 2024'. The NOAA MPA Inventory (v2024) represents a collection of data for Marine Protected Areas in the United States. Data are compiled from various federal, state, tribal and territorial entities to provide a publicly available source of comprehensive information on place-based marine conservation efforts under U.S. federal, state, territorial, local, a

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eb2b36aecb004f14ac29cf0260624291
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NOAA_MPA_Inventory_2023/FeatureServer
- Layer: `NOAA_MPA_Inventory` (`esriGeometryPolygon`)
- Owner: `MPA_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
