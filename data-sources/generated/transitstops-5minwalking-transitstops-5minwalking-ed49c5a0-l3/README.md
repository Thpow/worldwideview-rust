# Transit Stops 5minWalking

WorldWideView Rust data-source package for `arcgis.ed49c5a08639.l3`.

ArcGIS FeatureServer layer 'TransitStops_5minWalking' from 'TransitStops_5minWalking'. This buffer data layer shows areas that are within a 5 minute walk from an active transit stop in the Twin Cities metropolitan area. The buffer was calculated from TransitStops (published by Metropolitan Council and last updated Jan 22 2022) using the "Generate Drive Time Trade Areas" tool in ArcGIS Pro 2.9.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed49c5a086394043befd264223acda82
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/TransitStops_5minWalking/FeatureServer
- Layer: `TransitStops_5minWalking` (`esriGeometryPolygon`)
- Owner: `kerni016_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
