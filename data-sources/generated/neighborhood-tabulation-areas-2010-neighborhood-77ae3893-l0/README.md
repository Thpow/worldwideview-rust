# Neighborhood Tabulation Areas (2010) — Neighborhood

WorldWideView Rust data-source package for `arcgis.77ae38931459.l0`.

ArcGIS FeatureServer layer 'Neighborhood' from 'Neighborhood Tabulation Areas (2010)'. Projection areas were created using whole census tracts that were exact subdivisions of New York City's 55 Public Use Microdata Areas (PUMAs). (PUMAs were developed for use with the Census Bureau's Public Use Microdata Samples (PUMS) and are approximations of Community Districts.) Projection areas were not permitted to cross PUMA boundaries. Users 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=77ae389314594f708435afca4853c87c
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/NeighborhoodTabulationArea_view/FeatureServer
- Layer: `Neighborhood` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
