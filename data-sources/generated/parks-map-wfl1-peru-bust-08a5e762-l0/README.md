# Parks Map — Peru Bust

WorldWideView Rust data-source package for `arcgis.08a5e762af94.l0`.

ArcGIS FeatureServer layer 'Peru_Bust' from 'Parks Map_WFL1'. A map of the parks within Lake Forest Park. This map shows the amenities within each park along with the park boundary. Each amenity can be clicked on to show an image of the feature.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=08a5e762af944b519c44b7c64db050fd
- Service: https://services7.arcgis.com/LD3i16TenysvoOyS/arcgis/rest/services/Parks_Map_WFL1/FeatureServer
- Layer: `Peru_Bust` (`esriGeometryPoint`)
- Owner: `gisintern_LFP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
