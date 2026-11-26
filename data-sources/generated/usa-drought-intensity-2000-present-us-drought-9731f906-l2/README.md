# USA Drought Intensity 2000 - Present — US Drought

WorldWideView Rust data-source package for `arcgis.9731f9062afd.l2`.

ArcGIS FeatureServer layer 'US_Drought' from 'USA Drought Intensity 2000 - Present'. Weekly data updates revealing the extent of national drought conditions. Service layers are used to support the U.S. Drought Monitor Application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9731f9062afd45f2be7b3bf2e050fbfa
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/US_Drought_Intensity_v1/FeatureServer
- Layer: `US_Drought` (`esriGeometryPolygon`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
