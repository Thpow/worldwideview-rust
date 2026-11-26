# Neigh Assoc Community Resources — Library

WorldWideView Rust data-source package for `arcgis.e3e04f86a5a2.l4`.

ArcGIS FeatureServer layer 'Library' from 'NeighAssocCommunityResources'. Location of Community Resources and Neighborhood Associations within Pasadena, CA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3e04f86a5a24b55848645e5119427cd
- Service: https://services2.arcgis.com/zNjnZafDYCAJAbN0/arcgis/rest/services/NeighAssocCommunityResources/FeatureServer
- Layer: `Library` (`esriGeometryPoint`)
- Owner: `CityOfPasadenaCAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
