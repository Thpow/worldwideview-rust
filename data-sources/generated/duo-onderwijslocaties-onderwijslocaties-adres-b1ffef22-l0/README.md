# DUO Onderwijslocaties — Onderwijslocaties adres

WorldWideView Rust data-source package for `arcgis.b1ffef22b3d8.l0`.

ArcGIS FeatureServer layer 'Onderwijslocaties_adres' from 'DUO Onderwijslocaties'. Deze kaartlaag toont de adressen en panden van onderwijslocaties, zoals universteiten, basisscholen en middelbare scholen in Nederland. De data wordt maandelijks geactualiseerd en is afkomtig van DUO.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1ffef22b3d8427992498e55ff7dc2b9
- Service: https://services.arcgis.com/nSZVuSZjHpEZZbRo/arcgis/rest/services/DUO_Onderwijslocaties_1/FeatureServer
- Layer: `Onderwijslocaties_adres` (`esriGeometryPoint`)
- Owner: `Esri_NL_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
