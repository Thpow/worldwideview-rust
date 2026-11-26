# PV1 Flood — LOMA

WorldWideView Rust data-source package for `arcgis.1b03c1505fd3.l0`.

ArcGIS FeatureServer layer 'LOMA' from 'PV1_Flood'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b03c1505fd3497f8e5c1f305b40c37e
- Service: https://services3.arcgis.com/H1fomogcAqX4720J/arcgis/rest/services/PV1_Flood/FeatureServer
- Layer: `LOMA` (`esriGeometryPoint`)
- Owner: `nickn@grandisland.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
