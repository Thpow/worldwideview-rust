# Offshore Wind Speed and Direction

WorldWideView Rust data-source package for `arcgis.48fe146cd6b8.l0`.

ArcGIS FeatureServer layer 'Offshore Wind Speed and Direction' from 'Offshore Wind Speed and Direction'. These data represent the average monthly wind speed and direction at the surface of the ocean; knowledge of local wind conditions can impact navigation safety, in-water infrastructure design, and oceanographic forecast models. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=48fe146cd6b840e6b795d95c39a0dd78
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/OffshoreWindSpeedDirection/FeatureServer
- Layer: `Offshore Wind Speed and Direction` (`esriGeometryPoint`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
