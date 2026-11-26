# May2023 Emilia Romagna landslide temporal classification — RER2023 temporal classification

WorldWideView Rust data-source package for `arcgis.a4340059e172.l0`.

ArcGIS FeatureServer layer 'RER2023_temporal_classification' from 'May2023_EmiliaRomagna_landslide_temporal_classification'. Temporal classification of landslides mapped after the May 2023 Emilia-Romagna rainfall events. Landslides are classified as Event 1, Event 2, or Uncertain.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4340059e172462791100ef14eba8ce0
- Service: https://services6.arcgis.com/rbb2iNgQKjXE64T8/arcgis/rest/services/May2023_EmiliaRomagna_landslide_temporal_classification/FeatureServer
- Layer: `RER2023_temporal_classification` (`esriGeometryPolygon`)
- Owner: `francesco.becattini1@unifi.it_siaf`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
