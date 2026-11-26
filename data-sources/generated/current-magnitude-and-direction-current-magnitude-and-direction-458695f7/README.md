# Current Magnitude and Direction

WorldWideView Rust data-source package for `arcgis.458695f7597f.l0`.

ArcGIS FeatureServer layer 'Current Magnitude and Direction' from 'Current Magnitude and Direction'. Current speed and direction affect maritime commerce, search and rescue, climate and weather prediction, and ecosystem services.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=458695f7597f47698071a99de604d838
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/CurrentMagnitudeDirection/FeatureServer
- Layer: `Current Magnitude and Direction` (`esriGeometryPoint`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
