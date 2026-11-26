# Ibas UK — IBAs

WorldWideView Rust data-source package for `arcgis.c38f60f68f09.l0`.

ArcGIS FeatureServer layer 'IBAs' from 'IBAs UK'. The most important sites for birds are known as Important Bird Areas (IBAs). The IBA Programme of BirdLife International is a worldwide initiative aimed at identifying and protecting a network of sites, critical for the conservation of the world's birds. These sites were selected on the basis of the bird numbers and species complements they hold. I

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c38f60f68f094f269d90db26b1381837
- Service: https://services1.arcgis.com/h1C9f6qsGKmqXsVs/arcgis/rest/services/IBAs_UK/FeatureServer
- Layer: `IBAs` (`esriGeometryPolygon`)
- Owner: `maps_RSPB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
