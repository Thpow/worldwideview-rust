# 1 Plan for Connective City 2036 LSPS Projects — Spines

WorldWideView Rust data-source package for `arcgis.3545c55ec09a.l2`.

ArcGIS FeatureServer layer 'Spines' from '1 Plan for Connective City 2036_LSPS_Projects_WFL1'. This Plan reflects how we want the City to evolve as it welcomes an additional 135,000 residents and 44,000 workers by 2036. Connective City 2036 aims to integrate a variety of transport modes with different land uses so that more people can connect to more places within the City and beyond. It will help to improve the City’s ecological and river s

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3545c55ec09a4a45beabfb7d608a2af3
- Service: https://services2.arcgis.com/Ax17MufLaTdpFneh/arcgis/rest/services/1_Plan_for_Connective_City_2036_LSPS_Projects_WFL1/FeatureServer
- Layer: `Spines` (`esriGeometryPolyline`)
- Owner: `asset_systems_cbc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
