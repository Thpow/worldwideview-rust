# Omgevingsdiensten: Omgevingsdiensten

WorldWideView Rust data-source package for `arcgis.4da213418733.l0`.

ArcGIS FeatureServer layer 'Omgevingsdiensten' from 'Omgevingsdiensten'. Deze kaartlaag geeft de Omgevingsdiensten en Regionale Uitvoeringsdiensten in Nederland weer. De bronhouder is Omgevingsdienst en Esri Nederland.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4da2134187334080b2899a7d90886d01
- Service: https://services.arcgis.com/nSZVuSZjHpEZZbRo/arcgis/rest/services/Omgevingsdiensten/FeatureServer
- Layer: `Omgevingsdiensten` (`esriGeometryPolygon`)
- Owner: `Esri_NL_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
