# Planning Development — Enterprise Zone 1

WorldWideView Rust data-source package for `arcgis.a73067c4787f.l2`.

ArcGIS FeatureServer layer 'Enterprise Zone 1' from 'PlanningDevelopment'. Layers for Planning and Development

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a73067c4787f4cb9954809910a791321
- Service: https://services1.arcgis.com/nGsguNiHLn7MU4R4/arcgis/rest/services/PlanningDevelopment/FeatureServer
- Layer: `Enterprise Zone 1` (`esriGeometryPolygon`)
- Owner: `winzah`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
