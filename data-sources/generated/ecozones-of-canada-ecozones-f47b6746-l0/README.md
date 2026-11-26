# Ecozones of Canada — ecozones

WorldWideView Rust data-source package for `arcgis.f47b67469b05.l0`.

ArcGIS FeatureServer layer 'ecozones' from 'Ecozones of Canada'. A layer depciting the 15 ecozones of Canada.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f47b67469b0542d6afd6f6435cdbf692
- Service: https://services.arcgis.com/zmLUiqh7X11gGV2d/arcgis/rest/services/Ecozones/FeatureServer
- Layer: `ecozones` (`esriGeometryPolygon`)
- Owner: `esri_canada`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
