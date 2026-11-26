# Citizen Info Web — City Facility

WorldWideView Rust data-source package for `arcgis.21fd852ae5a3.l14`.

ArcGIS FeatureServer layer 'City Facility' from 'CitizenInfoWeb'. Trash Pickup schedule City of Fontana

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21fd852ae5a34bc48521691543cc3756
- Service: https://services1.arcgis.com/XhE4Nx2bBPScQrhF/arcgis/rest/services/CitizenInfoWeb/FeatureServer
- Layer: `City Facility` (`esriGeometryPoint`)
- Owner: `FontanaCA11`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
