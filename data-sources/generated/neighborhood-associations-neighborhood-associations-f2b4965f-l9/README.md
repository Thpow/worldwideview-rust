# Neighborhood Associations: Neighborhood_Associations

WorldWideView Rust data-source package for `arcgis.f2b4965f14ab.l9`.

ArcGIS FeatureServer layer 'Neighborhood_Associations' from 'Neighborhood Associations'. This dataset shows all the boundaries for neighborhood and homeowner associations registered with the City of San Antonio. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2b4965f14ab4821a6ebb8bd441b5cea
- Service: https://services.arcgis.com/g1fRTDLeMgspWrYp/arcgis/rest/services/Neighborhood_Associations/FeatureServer
- Layer: `Neighborhood_Associations` (`esriGeometryPolygon`)
- Owner: `CoSAGIS_Opendata`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
