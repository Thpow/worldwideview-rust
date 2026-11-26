# Offshore Oil and Gas Platforms

WorldWideView Rust data-source package for `arcgis.7d4678dadbd4.l0`.

ArcGIS FeatureServer layer 'Offshore Oil and Gas Platforms' from 'Offshore Oil and Gas Platforms'. These platforms are structures or ships used for oil and gas exploration, drilling, extraction, storage, and processing before delivery via pipeline or ship to a port or processing facility.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7d4678dadbd4436fbf24e43240d53c33
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/OffshoreOilGasPlatforms/FeatureServer
- Layer: `Offshore Oil and Gas Platforms` (`esriGeometryPoint`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
