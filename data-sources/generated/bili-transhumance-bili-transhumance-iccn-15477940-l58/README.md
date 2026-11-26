# Bili Transhumance — bili transhumance ICCN

WorldWideView Rust data-source package for `arcgis.15477940daea.l58`.

ArcGIS FeatureServer layer 'bili_transhumance_ICCN' from 'Bili Transhumance'. Transhumance routes in Bili Uele region. Source: AWF, ICCN, 2023. Informed by aerial and field survey data and satellite imagery. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=15477940daea4557929ac0b9f0d459a1
- Service: https://services2.arcgis.com/wwKl7HyGwhVWeWyy/arcgis/rest/services/Bili_Transhumance/FeatureServer
- Layer: `bili_transhumance_ICCN` (`esriGeometryPolyline`)
- Owner: `dgwilliams`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
