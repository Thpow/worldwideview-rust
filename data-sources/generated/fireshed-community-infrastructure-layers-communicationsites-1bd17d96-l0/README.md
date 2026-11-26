# Fireshed Community Infrastructure Layers — Communication Sites

WorldWideView Rust data-source package for `arcgis.1bd17d962d59.l0`.

ArcGIS FeatureServer layer 'CommunicationSites' from 'Fireshed Community Infrastructure Layers'. Fireshed Community Infrastructure Data derived from HVRA_NWRA geodatabase - Highly Valued Resources and Asset (HVRA) National Wildfire Risk Assessment (NWRA)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1bd17d962d594d97bd9e92f3c4471fae
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/FireshedCommunityInfrastructureLayers/FeatureServer
- Layer: `CommunicationSites` (`esriGeometryPoint`)
- Owner: `USFSMapsandApps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
