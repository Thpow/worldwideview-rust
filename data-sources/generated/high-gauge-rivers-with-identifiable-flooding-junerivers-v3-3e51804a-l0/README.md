# High gauge rivers with identifiable flooding — JuneRivers

WorldWideView Rust data-source package for `arcgis.3e51804a90b2.l0`.

ArcGIS FeatureServer layer 'JuneRivers_v3' from 'High gauge rivers with identifiable flooding'. This dataset uses the geometry from the EA's statutory main river dataset, with rivers chosen based on whether they recorded notably high river gauge levels during Storm Babet or Storm Henk. If there was a notably high gauge level in one of the counties chosen by policy teams, then that river is considered to have been notably high throughout that 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e51804a90b24baa99b7268559f039b1
- Service: https://services.arcgis.com/JJzESW51TqeY9uat/arcgis/rest/services/High_gauge_rivers_with_identifiable_flooding/FeatureServer
- Layer: `JuneRivers_v3` (`esriGeometryPolyline`)
- Owner: `GI_Tech_RPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
