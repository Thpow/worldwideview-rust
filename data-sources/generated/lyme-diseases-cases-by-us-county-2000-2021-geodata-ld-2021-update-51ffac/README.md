# Lyme_Diseases_Cases_by_US_County_2000_2021_Geodata: LD_2021_Update

WorldWideView Rust data-source package for `arcgis.51ffac48f33b.l0`.

ArcGIS FeatureServer layer 'LD_2021_Update' from 'Lyme_Diseases_Cases_by_US_County_2000_2021_Geodata'. This feature layer contains county by county case counts of Lyme disease from 2000 to 2021. United States only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51ffac48f33b46a7ae66ad84f0c32023
- Service: https://services3.arcgis.com/ZvidGQkLaDJxRSJ2/arcgis/rest/services/Lyme_Disease_2021_Update/FeatureServer
- Layer: `LD_2021_Update` (`esriGeometryPolygon`)
- Owner: `data_cdc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
