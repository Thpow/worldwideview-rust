# Phase 1 Clusters

WorldWideView Rust data-source package for `arcgis.672cb1de50b4.l0`.

ArcGIS FeatureServer layer 'Phase 1 Clusters' from 'Phase 1 Clusters'. This layer delivers a spatial representation of North Carolina's Round 1 NEVI sites. A single NEVI station will be built within each cluster, and respondents may propose a station within a one-mile drive distance of each interchange or at-grade intersection within each cluster. Published on Nov 28, 2023. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=672cb1de50b44ac2a22b472fe8e33d58
- Service: https://services.arcgis.com/NuWFvHYDMVmmxMeM/arcgis/rest/services/ClusterGroupPhase1/FeatureServer
- Layer: `Phase 1 Clusters` (`esriGeometryPolygon`)
- Owner: `NCDOT.GOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
