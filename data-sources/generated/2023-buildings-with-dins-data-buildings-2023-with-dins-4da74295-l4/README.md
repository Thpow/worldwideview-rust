# 2023 Buildings with DINS data — Buildings 2023 with DINS

WorldWideView Rust data-source package for `arcgis.4da742952a1a.l4`.

ArcGIS FeatureServer layer 'Buildings_2023_with_DINS' from '2023 Buildings with DINS data '. This GIS dataset contains building footprints depicting building shape and location in select portions of Los Angeles County, with DINS data as of January 27, 2025 from the Palisades and Eaton Fires attached to the building footprint. Building footprints with 1/4 mile of the Eaton and Palisades Fire Perimeters are included, but may not have DAMAGE 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4da742952a1a4b958218f57a53d7393e
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Buildings_2023_with_DINS/FeatureServer
- Layer: `Buildings_2023_with_DINS` (`esriGeometryPolygon`)
- Owner: `GHouts@dpw.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
