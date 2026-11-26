# Port of Tacoma Website Redesign Web Map Layers: Points of Interest

WorldWideView Rust data-source package for `arcgis.11b0444af98a.l0`.

ArcGIS FeatureServer layer 'Points of Interest' from 'Port of Tacoma Website Redesign Web Map Layers'. These layers include the feature services for the Port of Tacoma Website Redesign. The layers include points of interest, terminals, port parcels and publicly accessible habitat sites.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=11b0444af98a41be83cb9acbea5bd0e5
- Service: https://services1.arcgis.com/Z3QKm39v9Qbs2IR5/arcgis/rest/services/Port_of_Tacoma_website_redesign_testing/FeatureServer
- Layer: `Points of Interest` (`esriGeometryPoint`)
- Owner: `barcher_POT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
