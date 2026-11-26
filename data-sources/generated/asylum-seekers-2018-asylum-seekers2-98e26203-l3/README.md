# Asylum Seekers 2018 — asylum seekers2

WorldWideView Rust data-source package for `arcgis.98e26203ad6c.l3`.

ArcGIS FeatureServer layer 'asylum_seekers2' from 'Asylum Seekers 2018'. The asylum seekers data is from the United Nations Refugee Agency for 2014

- ArcGIS item: https://www.arcgis.com/home/item.html?id=98e26203ad6c4773b5aeff4dfe0fcc05
- Service: https://services6.arcgis.com/T8YQJgvRBuOztSrZ/arcgis/rest/services/Asylum_Seekers/FeatureServer
- Layer: `asylum_seekers2` (`esriGeometryPolygon`)
- Owner: `EISimmons`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
