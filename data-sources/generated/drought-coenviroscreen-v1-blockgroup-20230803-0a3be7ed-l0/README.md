# Drought

WorldWideView Rust data-source package for `arcgis.0a3be7ed26d0.l0`.

ArcGIS FeatureServer layer 'COEnviroScreen_v1_BlockGroup_20230803' from 'Drought'. FOR PLATFORM TESTING. Main Hosted Feature Layer. This dataset includes Colorado EnviroScreen data at the census block group (CBG) level from version 1 of the tool, published in June 2022. Variables include...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a3be7ed26d04c0f86d83bbcbbf7cc10
- Service: https://services3.arcgis.com/66aUo8zsujfVXRIT/arcgis/rest/services/Drought/FeatureServer
- Layer: `COEnviroScreen_v1_BlockGroup_20230803` (`esriGeometryPolygon`)
- Owner: `CDPHE_EJP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
