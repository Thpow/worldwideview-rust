# Dams (MassEOEEA)

WorldWideView Rust data-source package for `arcgis.3bd7ab094701.l9`.

ArcGIS FeatureServer layer 'Dams' from 'Dams'. Points derived from a dam safety database maintained by the Massachusetts Office of Dam Safety. Please use the MassGIS service - https://arcgisserver.digital.mass.gov/arcgisserver/rest/services/AGOL/Dams/FeatureServer - instead of this.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3bd7ab094701438589ca72d67cf7ea06
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/Dams/FeatureServer
- Layer: `Dams` (`esriGeometryPoint`)
- Owner: `MassEOEEA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
