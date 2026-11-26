# Lane County Final Damage Assessments — Lane County HFFDA

WorldWideView Rust data-source package for `arcgis.b16539f8d657.l0`.

ArcGIS FeatureServer layer 'LaneCountyHFFDA' from 'Lane County Final Damage Assessments'. Final damage assessment layer from Lane County. Point of contact is Adam Vellutini, Lane County GIS. This layer is a copy of date, found here: https://geo.maps.arcgis.com/home/item.html?id=353e232021a64cf7878539f352f02feb

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b16539f8d6574374b64aebb27b24132c
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/LaneCounty_FinalDA/FeatureServer
- Layer: `LaneCountyHFFDA` (`esriGeometryPoint`)
- Owner: `Oregon_OEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
