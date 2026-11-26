# Pacific Coast Volcano Status

WorldWideView Rust data-source package for `arcgis.502781ea2294.l0`.

ArcGIS FeatureServer layer 'Volcano_Status' from 'Pacific Coast Volcano Status'. Live volcano status from USGS Volcanoes program. Indicates the current status of volcanoes with symbology reflecting each volcano watch, warning, or advisory in place.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=502781ea229442daadeaeb46e3fc3ed0
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Volcano_Status_Public/FeatureServer
- Layer: `Volcano_Status` (`esriGeometryPoint`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
