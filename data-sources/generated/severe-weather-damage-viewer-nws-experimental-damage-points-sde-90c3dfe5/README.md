# Severe Weather Damage Viewer (NWS, Experimental)

WorldWideView Rust data-source package for `arcgis.90c3dfe5c62c.l0`.

ArcGIS FeatureServer layer 'Damage Points SDE' from 'Severe Weather Damage Viewer (NWS, Experimental)'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=90c3dfe5c62c4d9ca944f7ffb49201ba
- Service: https://services.dat.noaa.gov/arcgis/rest/services/nws_damageassessmenttoolkit/DamageViewer/FeatureServer
- Layer: `Damage Points SDE` (`esriGeometryPoint`)
- Owner: `UMB_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
