# All quakes in small area over m5

WorldWideView Rust data-source package for `arcgis.6089a6e80eba.l0`.

ArcGIS FeatureServer layer 'All_quakes_in_small_area_over_m5' from 'All_quakes_in_small_area_over_m5'. A small sample of GeoNet CSV historical earthquake data extracted, copied and published as a hosted feature layer. Used by Waikato Regional Council to configure the symbology for historical significant earthquakes in the Council's Hazards Portal Earthquakes and Landslides webmap.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6089a6e80eba4a7b9419bf84792039bc
- Service: https://services.arcgis.com/2bzQ0Ix3iO7MItUa/arcgis/rest/services/All_quakes_in_small_area_over_m5/FeatureServer
- Layer: `All_quakes_in_small_area_over_m5` (`esriGeometryPoint`)
- Owner: `Derek.Phyn_waikatoregion`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
