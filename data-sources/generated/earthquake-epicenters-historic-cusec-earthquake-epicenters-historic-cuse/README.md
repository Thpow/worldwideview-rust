# Earthquake Epicenters Historic CUSEC

WorldWideView Rust data-source package for `arcgis.c7b96d542e2d.l0`.

ArcGIS FeatureServer layer 'earthquake_epicenters_historic_cusec' from 'EARTHQUAKE_EPICENTERS_HISTORIC_CUSEC'. This data shows the locations of all known historical earthquakes in the eight states comprising the Central United States Earthquake Consortium (CUSEC) with a moment with a moment magnitude (Mw) equal to or greater than 3.0.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c7b96d542e2d42b5a3fa4853955df537
- Service: https://services5.arcgis.com/IbvYBHPoRfsshd4f/arcgis/rest/services/earthquake_epicenters_historic_cusec/FeatureServer
- Layer: `earthquake_epicenters_historic_cusec` (`esriGeometryPoint`)
- Owner: `igsmap_IGSMap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
