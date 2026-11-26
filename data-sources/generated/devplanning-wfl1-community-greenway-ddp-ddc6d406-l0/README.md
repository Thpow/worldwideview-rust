# DevPlanning — Community Greenway ddp

WorldWideView Rust data-source package for `arcgis.ddc6d406095f.l0`.

ArcGIS FeatureServer layer 'Community_Greenway_ddp' from 'DevPlanning_WFL1'. Need to update symbology

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ddc6d406095f4536a9acf16339358af2
- Service: https://services6.arcgis.com/WcjS4Ep4z5C5zMF7/arcgis/rest/services/DevPlanning_WFL1/FeatureServer
- Layer: `Community_Greenway_ddp` (`esriGeometryPoint`)
- Owner: `khanna`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
