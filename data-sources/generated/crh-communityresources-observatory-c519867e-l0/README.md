# CRH Community Resources — Observatory

WorldWideView Rust data-source package for `arcgis.c519867e834b.l0`.

ArcGIS FeatureServer layer 'Observatory' from 'CRH_CommunityResources'. City of Richmond Hill (CRH) comunity resources data set.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c519867e834b488987e85f1ba2920045
- Service: https://services5.arcgis.com/cu2HFDk7AqvG7e31/arcgis/rest/services/CRH_CommunityResources/FeatureServer
- Layer: `Observatory` (`esriGeometryPoint`)
- Owner: `TRHAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
