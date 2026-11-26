# Argo Network Real Time Locations (Feature Service) — Latest Locations

WorldWideView Rust data-source package for `arcgis.ba0f32624e1d.l1`.

ArcGIS FeatureServer layer 'Latest_Locations' from 'Argo Network Real Time Locations (Feature Service)'. Argo floats' latest and deployment locations: one layer to represent deployment location of the floats, the second one contains the latest location of each float, according to the data transmitted to the Global Data Assembly Centres (GDAC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ba0f32624e1d42caa907c6d6eb0414fb
- Service: https://www.ocean-ops.org/arcgisserver/rest/services/Argo/ARGOLocations/FeatureServer
- Layer: `Latest_Locations` (`esriGeometryPoint`)
- Owner: `OceanOPS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
