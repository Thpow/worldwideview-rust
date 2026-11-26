# 2020 Census Block Groups Top 50 American Community Survey Data with Seattle Neighborhoods

WorldWideView Rust data-source package for `arcgis.ff59dc88bfab.l0`.

ArcGIS FeatureServer layer 'CensusBGGEO_2020' from '2020 Census Block Groups Top 50 American Community Survey Data with Seattle Neighborhoods'. U.S. Census Bureau 2020 block groups within the City of Seattle with American Community Survey (ACS) 5-year series data of frequently requested topics. Data is pulled from block group tables for the most recent ACS vintage. Seattle neighborhood geography of Council Districts, Comprehensive Plan Growth Areas are also included based on block group as

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff59dc88bfab4eb3bc4cd11eaf67ec2a
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/CensusBGGEO_2020/FeatureServer
- Layer: `CensusBGGEO_2020` (`esriGeometryPolygon`)
- Owner: `Planning_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
