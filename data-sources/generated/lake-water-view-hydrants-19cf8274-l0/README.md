# Lake Water View — Hydrants

WorldWideView Rust data-source package for `arcgis.19cf82744d9d.l0`.

ArcGIS FeatureServer layer 'Hydrants' from 'Lake Water View'. Hydrants, maintained by Waukesha Water Utility (WWU).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=19cf82744d9d48ffad1df016073f3fb2
- Service: https://services6.arcgis.com/QbV7DVTtrU1HrF5i/arcgis/rest/services/Lake_Water_View/FeatureServer
- Layer: `Hydrants` (`esriGeometryPoint`)
- Owner: `nellifson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
