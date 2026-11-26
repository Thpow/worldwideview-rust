# Lisspep — Conflicting Areas

WorldWideView Rust data-source package for `arcgis.df383c306688.l0`.

ArcGIS FeatureServer layer 'Conflicting Areas' from 'LISSPEP'. pep liss boundaries

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df383c3066884c1da028f55e343114c2
- Service: https://services.arcgis.com/JsDD4qdG5r2a7hR5/arcgis/rest/services/LISSPEP/FeatureServer
- Layer: `Conflicting Areas` (`esriGeometryPolygon`)
- Owner: `Sarah.Schaefer_SuffolkGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
