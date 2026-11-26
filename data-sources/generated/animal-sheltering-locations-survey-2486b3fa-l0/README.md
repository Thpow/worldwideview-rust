# Animal Sheltering Locations — survey

WorldWideView Rust data-source package for `arcgis.2486b3fa25f5.l0`.

ArcGIS FeatureServer layer 'survey' from 'Animal Sheltering Locations'. Set of data that indicates those locations that indicate the locations accepting sheltering for animals.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2486b3fa25f54e4a9c6e77aa0315d28d
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Animal_Sheltering_Locations/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `Oregon_OEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
