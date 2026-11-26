# Kansas Arboretums

WorldWideView Rust data-source package for `arcgis.c1b154313e98.l0`.

ArcGIS FeatureServer layer 'Arboretums' from 'Kansas Arboretums '. Arboretums in or around Kansas that have species identified and labeled. These areas are open to the public to learn about the diversity of trees that can grow locally.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c1b154313e984ca792f27d962f03adf1
- Service: https://services.arcgis.com/djZgF6YJCuO8rbmH/arcgis/rest/services/Arboretums_Public/FeatureServer
- Layer: `Arboretums` (`esriGeometryPoint`)
- Owner: `KFS_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
