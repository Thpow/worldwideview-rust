# Fiber Infrastrusture 90mBuffer 5Aug2025

WorldWideView Rust data-source package for `arcgis.dc30b0bfd6bb.l6`.

ArcGIS FeatureServer layer 'Fiber_Infrastrusture_90mBuffer_5Aug2025' from 'Traditional Fiber Area 90m Buffer 20250414'. Potential service area for traditional fiber internet. Service area was created by using a 90m buffer from traditional fiber infrastructure to help facilitate the decision making process for customer amiability and sign ups. This buffer was originally 500ft and then revised to 90m/295ft. 27 June 2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dc30b0bfd6bb40d09130bcc201a18374
- Service: https://services5.arcgis.com/Rh3p6jlaIKVa2VfP/arcgis/rest/services/Fiber_Service_Area_20250313/FeatureServer
- Layer: `Fiber_Infrastrusture_90mBuffer_5Aug2025` (`esriGeometryPolygon`)
- Owner: `EnetAthenaAli`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
