# US Drought by State — US Drought

WorldWideView Rust data-source package for `arcgis.3663691f55f5.l2`.

ArcGIS FeatureServer layer 'US_Drought' from 'US Drought by State'. Weekly data updates revealing the extent of national drought conditions. Service layers are used to support the U.S. Drought Monitor Application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3663691f55f54186b9f2757ec4737408
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/US_Drought_Intensity_v1/FeatureServer
- Layer: `US_Drought` (`esriGeometryPolygon`)
- Owner: `a.moreno8101@student.sbccd.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
