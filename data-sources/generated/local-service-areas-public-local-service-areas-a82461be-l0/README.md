# Local Service Areas (public) — Local Service Areas

WorldWideView Rust data-source package for `arcgis.a82461be1555.l0`.

ArcGIS FeatureServer layer 'Local Service Areas' from 'Local Service Areas (public)'. Ophir and Red Mountain Local Service Area boundaries (2020).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a82461be15554efaa02f1fa2ae63e701
- Service: https://services2.arcgis.com/MdQGqKoSXWzxRMkz/arcgis/rest/services/Local_Service_Areas_(public)/FeatureServer
- Layer: `Local Service Areas` (`esriGeometryPolygon`)
- Owner: `RosslandCity`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
