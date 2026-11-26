# council campaign sar plot

WorldWideView Rust data-source package for `arcgis.01fe8fbc6658.l10`.

ArcGIS FeatureServer layer 'council_campaign_sar_plot' from 'council_campaign_sar_plot'. This data provides spatial representation of corner vertices, and geographic coordinates (UTM and decimal degrees) for identifying the centroid of 100m x 100m SAR plots. Plots represent the area within which soil moisture measurements and soil samples were collected during the Synthetic Aperture Radar (SAR) campaign in collaboration with NASA's Arc

- ArcGIS item: https://www.arcgis.com/home/item.html?id=01fe8fbc665840f4add3fd7f34741704
- Service: https://services.arcgis.com/UnTXoPXBYERF0OH6/arcgis/rest/services/council_campaign_sar_plot/FeatureServer
- Layer: `council_campaign_sar_plot` (`esriGeometryPolygon`)
- Owner: `afaxon_IGTLab`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
