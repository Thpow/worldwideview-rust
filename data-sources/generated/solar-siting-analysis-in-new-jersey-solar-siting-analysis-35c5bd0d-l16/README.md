# Solar Siting Analysis in New Jersey — Solar Siting Analysis

WorldWideView Rust data-source package for `arcgis.35c5bd0daa70.l16`.

ArcGIS FeatureServer layer 'Solar Siting Analysis' from 'Solar Siting Analysis in New Jersey'. The purpose of this analysis is to aid the New Jersey Department of Environmental Protection (NJDEP or the Department), local communities and potential solar developers in planning for solar installations by distinguishing between lands where the Department encourages solar development from those where the Department discourages solar development. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=35c5bd0daa7042208a5edbff74ca39ba
- Service: https://services1.arcgis.com/QWdNfRs7lkPq4g4Q/arcgis/rest/services/Solar_Siting_Analysis/FeatureServer
- Layer: `Solar Siting Analysis` (`esriGeometryPolygon`)
- Owner: `NJDEPBGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
