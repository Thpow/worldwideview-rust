# 2026 NHDES Healthy Swimming Mapper : Beach Mapper Points

WorldWideView Rust data-source package for `arcgis.25c31a6d0713.l0`.

ArcGIS FeatureServer layer 'Beach Mapper Points' from '2026 NHDES Healthy Swimming Mapper '. The Healthy Swimming Mapper is an interactive public web map that helps users make informed decisions before recreating in New Hampshire waters. It displays routinely monitored beach locations from the NHDES Beach Inspection Program, including real-time advisory status based on fecal bacteria levels, as well as reported cyanobacteria bloom location

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25c31a6d07134c5689c3a5a7b97606fd
- Service: https://services1.arcgis.com/MAcUimSes4gPY4sM/arcgis/rest/services/2024_Healthy_Swimming_Mapper_V2_WFL1/FeatureServer
- Layer: `Beach Mapper Points` (`esriGeometryMultipoint`)
- Owner: `CyanoHAB_NHDES`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
