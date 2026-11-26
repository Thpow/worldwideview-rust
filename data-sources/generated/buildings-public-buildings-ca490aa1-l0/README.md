# Buildings Public — Buildings (LakeCounty Forest Preserves)

WorldWideView Rust data-source package for `arcgis.ca490aa190bb.l0`.

ArcGIS FeatureServer layer 'Buildings' from 'Buildings_Public'. Building Points and Outlines

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca490aa190bb42ecb57ba460d1c39161
- Service: https://services1.arcgis.com/OSvSLSpuEnbSu0lj/arcgis/rest/services/Buildings_Public/FeatureServer
- Layer: `Buildings` (`esriGeometryPoint`)
- Owner: `LakeCounty_ForestPreserves`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
