# Tahoe Aquatic Invasive Species (AIS) Inspection Stations

WorldWideView Rust data-source package for `arcgis.bfd8b5919507.l0`.

ArcGIS FeatureServer layer 'Inspection_Stations' from 'Tahoe Aquatic Invasive Species (AIS) Inspection Stations'. Spatial data of roadside inspection stations in Lake Tahoe for aquatic invasive species control and watercraft decontamination operations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bfd8b5919507436996fe2993e576adc3
- Service: https://services5.arcgis.com/fXXSUzHD5JjcOt1v/arcgis/rest/services/Inspection_Stations/FeatureServer
- Layer: `Inspection_Stations` (`esriGeometryPoint`)
- Owner: `amydalayna`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
