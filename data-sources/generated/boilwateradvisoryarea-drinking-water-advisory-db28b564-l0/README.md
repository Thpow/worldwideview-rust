# Boil Water Advisory Area — Drinking Water Advisory

WorldWideView Rust data-source package for `arcgis.db28b5641f6a.l0`.

ArcGIS FeatureServer layer 'Drinking Water Advisory' from 'BoilWaterAdvisoryArea'. Enables water utilities to communicate with the public about drinking water alerts and advisories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db28b5641f6a41b096db1aeda451d289
- Service: https://services1.arcgis.com/EPXb1p5YttfWtj8l/arcgis/rest/services/BoilWaterAdvisoryArea/FeatureServer
- Layer: `Drinking Water Advisory` (`esriGeometryPolygon`)
- Owner: `jonesm1961`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
