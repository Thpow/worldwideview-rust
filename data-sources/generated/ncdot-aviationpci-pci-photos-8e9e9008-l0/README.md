# NCDOT AviationPCI — PCI Photos

WorldWideView Rust data-source package for `arcgis.8e9e9008df9a.l0`.

ArcGIS FeatureServer layer 'PCI Photos' from 'NCDOT_AviationPCI'.  NCDOT Aviation PCI layer provides information on pavement conditions from 69 airports in 2019 across North Carolina.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e9e9008df9a4c64a836e7e99392bcd9
- Service: https://services.arcgis.com/NuWFvHYDMVmmxMeM/arcgis/rest/services/NCDOT_AviationPCI/FeatureServer
- Layer: `PCI Photos` (`esriGeometryPoint`)
- Owner: `Aviation.NCDOT.GOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
