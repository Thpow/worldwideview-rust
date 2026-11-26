# COP Incidents

WorldWideView Rust data-source package for `arcgis.df7585327b02.l13`.

ArcGIS FeatureServer layer 'Incidents' from 'COP Incidents'. Security incidents in Riyadh - mock up

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df7585327b024975a4d1bb3736c21577
- Service: https://services9.arcgis.com/FwQHXrFfH1FAs234/arcgis/rest/services/COP_Incidents/FeatureServer
- Layer: `Incidents` (`esriGeometryPoint`)
- Owner: `jeades_ngse`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
