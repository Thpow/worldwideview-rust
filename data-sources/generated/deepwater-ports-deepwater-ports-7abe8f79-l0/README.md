# Deepwater Ports

WorldWideView Rust data-source package for `arcgis.7abe8f79d04d.l0`.

ArcGIS FeatureServer layer 'Deepwater Ports' from 'Deepwater Ports'. Deepwater ports are facilities where oil or natural gas is transferred between a vessel and onshore storage facilities. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7abe8f79d04d48308087ddb709a36811
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/DeepwaterPorts/FeatureServer
- Layer: `Deepwater Ports` (`esriGeometryPoint`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
