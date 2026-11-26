# Moorings (Public) — Moorings

WorldWideView Rust data-source package for `arcgis.186d23ac3fa0.l0`.

ArcGIS FeatureServer layer 'Moorings' from 'Moorings (Public)'. Public layer depicting locations of Moorings in Northland.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=186d23ac3fa0453a9722411bb0fbe4bc
- Service: https://services2.arcgis.com/J8errK5dyxu7Xjf7/arcgis/rest/services/IRIS_Moorings__Public/FeatureServer
- Layer: `Moorings` (`esriGeometryPoint`)
- Owner: `NRC_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
