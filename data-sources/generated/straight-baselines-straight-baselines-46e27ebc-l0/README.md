# Straight Baselines

WorldWideView Rust data-source package for `arcgis.46e27ebc2b5c.l0`.

ArcGIS FeatureServer layer 'Straight_Baselines' from 'Straight Baselines'. A baseline is the line from which the seaward limits of a State's territorial sea and certain other maritime zones of jurisdiction are measured. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=46e27ebc2b5c429aafeddf263c625829
- Service: https://services-eu1.arcgis.com/2zdLB7oo67wV4Ezg/arcgis/rest/services/Straight_Baselines/FeatureServer
- Layer: `Straight_Baselines` (`esriGeometryPolyline`)
- Owner: `ecunningham@marine.ie_ie_marine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
