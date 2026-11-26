# Shoreline Street Ends

WorldWideView Rust data-source package for `arcgis.41887d99ce4b.l0`.

ArcGIS FeatureServer layer 'Shoreline Street Ends' from 'Shoreline Street Ends'. The data includes shoreline street ends located within the Seattle City Limits. The information includes the nearest cross street, common place name, right-of-way width, status of the street end (Vacated, Public Access, In Water Use, Industrial

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41887d99ce4b47908aaacefb4d8d2732
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Shoreline_Street_Ends/FeatureServer
- Layer: `Shoreline Street Ends` (`esriGeometryPoint`)
- Owner: `Transportation_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
