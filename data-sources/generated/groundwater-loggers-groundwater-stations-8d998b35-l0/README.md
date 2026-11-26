# groundwater loggers — Groundwater Stations

WorldWideView Rust data-source package for `arcgis.8d998b35eae9.l0`.

ArcGIS FeatureServer layer 'Groundwater Stations' from 'groundwater_loggers'. Through implementation of the Lower Colorado River (LCR) Multi-species Conservation Program (MSCP), the Bureau of Reclamation (Reclamation) is tasked with the creation and maintenance of habitat to conserve 26 covered species, while potentially benefitting five additional evaluation species. To achieve these objectives, the Habitat Conservation Pla

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d998b35eae94d418859489fb13ada85
- Service: https://services1.arcgis.com/lDFzr3JyGEn5Eymu/arcgis/rest/services/groundwater_loggers/FeatureServer
- Layer: `Groundwater Stations` (`esriGeometryPoint`)
- Owner: `elija.flores@audubon.org_audubon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
