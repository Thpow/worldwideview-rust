# Kadena Special Use Airspace

WorldWideView Rust data-source package for `arcgis.4ab35d339ef4.l8`.

ArcGIS FeatureServer layer 'Special Use Airspace' from 'Kadena Special Use Airspace'. Feature layer for US Forces - Kadena (Okinawa, Japan).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4ab35d339ef4421bb405801e0c10b417
- Service: https://services5.arcgis.com/DzCDf9ACTMZgB0Wd/arcgis/rest/services/Kadena_Special_Use_Airspace/FeatureServer
- Layer: `Special Use Airspace` (`esriGeometryPolygon`)
- Owner: `jacob.hogue_ASL_PROD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
