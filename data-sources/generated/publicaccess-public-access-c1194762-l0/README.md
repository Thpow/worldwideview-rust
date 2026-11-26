# PublicAccess: Public Access

WorldWideView Rust data-source package for `arcgis.c119476243ec.l0`.

ArcGIS FeatureServer layer 'Public Access' from 'PublicAccess'. Lake County Forest Preserves public access locations (trails and vehicular access).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c119476243ec4252b42e4cbc57916750
- Service: https://services1.arcgis.com/OSvSLSpuEnbSu0lj/arcgis/rest/services/PublicAccess/FeatureServer
- Layer: `Public Access` (`esriGeometryPoint`)
- Owner: `LakeCounty_ForestPreserves`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
