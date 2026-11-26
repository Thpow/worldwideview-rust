# Landmarks — Landmark

WorldWideView Rust data-source package for `arcgis.462a18bf1f9f.l0`.

ArcGIS FeatureServer layer 'Landmark' from 'Landmarks'. Point locations for sites, buildings, vehicles, vessels, and street clocks that have been designated as Historic City Landmarks subject to protection by City Ordinance.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=462a18bf1f9f459eb7fd8ea08c843880
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Landmarks/FeatureServer
- Layer: `Landmark` (`esriGeometryPoint`)
- Owner: `SDCI_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
