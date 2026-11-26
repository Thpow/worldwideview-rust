# LowerBris Anthro — dams weirs

WorldWideView Rust data-source package for `arcgis.725391fb09d2.l2`.

ArcGIS FeatureServer layer 'dams_weirs' from 'LowerBris_Anthro'. Lower Brisbane map journal anthropogenic components

- ArcGIS item: https://www.arcgis.com/home/item.html?id=725391fb09d24f7785d9009c36029990
- Service: https://services1.arcgis.com/HrMiNYsSqqPpLTDE/arcgis/rest/services/LowerBris_Anthro/FeatureServer
- Layer: `dams_weirs` (`esriGeometryPoint`)
- Owner: `wetlands_qgsp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
