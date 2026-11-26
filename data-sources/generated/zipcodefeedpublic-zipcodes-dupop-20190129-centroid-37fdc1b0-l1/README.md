# ZipCodeFeedPublic: ZipCodes_DUPop_20190129_Centroid

WorldWideView Rust data-source package for `arcgis.37fdc1b05a75.l1`.

ArcGIS FeatureServer layer 'ZipCodes_DUPop_20190129_Centroid' from 'ZipCodeFeedPublic'. Total Cases by zipcode, fed from Health Dept. daily CSV uploads.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37fdc1b05a7546cca0b555a2fbfd3450
- Service: https://services.arcgis.com/iCGWaR7ZHc5saRIl/arcgis/rest/services/ZipCodeFeed_public/FeatureServer
- Layer: `ZipCodes_DUPop_20190129_Centroid` (`esriGeometryPoint`)
- Owner: `washoe_creator`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
